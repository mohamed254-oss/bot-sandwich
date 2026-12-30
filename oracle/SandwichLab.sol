// SPDX-License-Identifier: UNLICENSED
pragma solidity 0.8.28;

/// Banc d'essai de l'oracle : rejoue un triplet achat / victime / vente sur une
/// vraie paire Uniswap v2 (bytecode officiel, solc 0.5.16) et mesure le profit
/// par différence de soldes. Aucune formule de pricer ici : seul
/// `getAmountOut` de UniswapV2Library sert à choisir le montant que chaque swap
/// retire, comme le ferait le routeur. Frais nuls ici, comme la paire (ADR-001 §7) ;
/// SandwichLabFrais.sol est la variante à 0,3 %, hors oracle de formule.

interface IERC20 {
    function transfer(address to, uint256 value) external returns (bool);
    function balanceOf(address owner) external view returns (uint256);
}

interface IUniswapV2Factory {
    function createPair(address a, address b) external returns (address);
}

interface IUniswapV2Pair {
    function token0() external view returns (address);
    function getReserves() external view returns (uint112, uint112, uint32);
    function mint(address to) external returns (uint256);
    function swap(uint256 out0, uint256 out1, address to, bytes calldata data) external;
}

library Swap {
    /// UniswapV2Library.getAmountOut, frais `fee` en millièmes (3 en v2 officiel).
    function amountOut(uint256 amountIn, uint256 reserveIn, uint256 reserveOut, uint256 fee)
        internal
        pure
        returns (uint256)
    {
        uint256 net = amountIn * (1000 - fee);
        return (net * reserveOut) / (reserveIn * 1000 + net);
    }

    /// Vend `amountIn` de `tokenIn` sur `pair`, envoie le produit à `to`.
    function sell(IUniswapV2Pair pair, address tokenIn, uint256 amountIn, address to, uint256 fee)
        internal
        returns (uint256 out)
    {
        (uint256 r0, uint256 r1,) = pair.getReserves();
        bool inIs0 = pair.token0() == tokenIn;
        out = inIs0 ? amountOut(amountIn, r0, r1, fee) : amountOut(amountIn, r1, r0, fee);
        require(IERC20(tokenIn).transfer(address(pair), amountIn), "transfer");
        if (inIs0) pair.swap(0, out, to, "");
        else pair.swap(out, 0, to, "");
    }
}

/// Compte séparé pour la victime, avec sa tolérance de slippage (`minOut`).
contract Victim {
    function swap(IUniswapV2Pair pair, address tokenIn, uint256 amountIn, uint256 minOut, uint256 fee)
        external
        returns (uint256 out)
    {
        (uint256 r0, uint256 r1,) = pair.getReserves();
        bool inIs0 = pair.token0() == tokenIn;
        uint256 quoted = inIs0 ? Swap.amountOut(amountIn, r0, r1, fee) : Swap.amountOut(amountIn, r1, r0, fee);
        require(quoted >= minOut, "slippage");
        out = Swap.sell(pair, tokenIn, amountIn, address(this), fee);
    }
}

contract SandwichLab {
    struct Result {
        int256 profit; // Π, en unités du jeton X, mesuré par soldes
        uint256 frontOut; // Y reçu par l'achat de tête
        uint256 victimOut; // Y reçu par la victime (0 si elle a reverté)
        uint256 backOut; // X reçu par la vente de queue
        bool victimReverted;
    }

    IUniswapV2Factory public immutable factory;
    bytes public erc20Code;
    Result public last;

    event Played(
        uint256 x, uint256 y, uint256 a, uint256 dx, uint256 minOut,
        int256 profit, uint256 frontOut, uint256 victimOut, uint256 backOut, bool victimReverted
    );

    constructor(bytes memory factoryCode, bytes memory _erc20Code) {
        bytes memory init = abi.encodePacked(factoryCode, abi.encode(address(0)));
        address f;
        assembly {
            f := create(0, add(init, 0x20), mload(init))
        }
        require(f != address(0), "factory");
        factory = IUniswapV2Factory(f);
        erc20Code = _erc20Code;
    }

    function _token(uint256 supply) internal returns (IERC20 t) {
        bytes memory init = abi.encodePacked(erc20Code, abi.encode(supply));
        assembly {
            t := create(0, add(init, 0x20), mload(init))
        }
        require(address(t) != address(0), "erc20");
    }

    /// Frais de la paire en millièmes : nuls pour l'oracle de formule.
    function _feePerMille() internal pure virtual returns (uint256) {
        return 0;
    }

    /// Pool (x de X, y de Y) neuve ; achat de tête de `a` X, victime qui vend
    /// `dx` X avec au moins `minOut` Y, vente de queue de tout le Y acheté.
    function play(uint256 x, uint256 y, uint256 a, uint256 dx, uint256 minOut)
        external
        returns (Result memory r)
    {
        uint256 fee = _feePerMille();
        IERC20 tx_ = _token(x + a + dx);
        IERC20 ty = _token(y);
        IUniswapV2Pair pair = IUniswapV2Pair(factory.createPair(address(tx_), address(ty)));
        require(tx_.transfer(address(pair), x) && ty.transfer(address(pair), y), "seed");
        pair.mint(address(0xdead));

        Victim victim = new Victim();
        require(tx_.transfer(address(victim), dx), "fund");

        uint256 before = tx_.balanceOf(address(this));
        r.frontOut = a == 0 ? 0 : Swap.sell(pair, address(tx_), a, address(this), fee);
        try victim.swap(pair, address(tx_), dx, minOut, fee) returns (uint256 out) {
            r.victimOut = out;
        } catch {
            r.victimReverted = true;
        }
        r.backOut = r.frontOut == 0 ? 0 : Swap.sell(pair, address(ty), r.frontOut, address(this), fee);
        r.profit = int256(tx_.balanceOf(address(this))) - int256(before);

        last = r;
        emit Played(x, y, a, dx, minOut, r.profit, r.frontOut, r.victimOut, r.backOut, r.victimReverted);
    }
}
