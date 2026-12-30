// SPDX-License-Identifier: UNLICENSED
pragma solidity 0.8.28;

import {SandwichLab} from "./SandwichLab.sol";

/// Même banc sur la paire Uniswap v2 officielle, à 0,3 % de frais. Sert uniquement
/// au test d'intégration des frais, jamais à l'oracle de formule (ADR-001 §7).
contract SandwichLabFrais is SandwichLab {
    constructor(bytes memory factoryCode, bytes memory erc20) SandwichLab(factoryCode, erc20) {}

    function _feePerMille() internal pure override returns (uint256) {
        return 3;
    }
}
