//! Pricer : implémentation telle quelle de l'ADR-001, annexe A (normative).
//!
//! Pool à produit constant, deux actifs, frais nuls. Notations : `x` réserve de l'actif
//! de cotation, `a` montant du searcher, `dx` (Δx) vente de la victime, `s` tolérance de
//! slippage de la victime, `r = a/x`, `u = Δx/x`. Toutes les grandeurs dans la même
//! unité (USD selon l'annexe). Aucun arrondi intermédiaire.

/// Profit Π du sandwich achat / victime / revente, ou `None` hors domaine.
///
/// - `x ≤ 0` → `None` ;
/// - entrée non finie, `a < 0` ou `Δx < 0` → `None` (ce ne sont pas des montants) ;
/// - `a = 0` → `Some(0)` ; `Δx = 0` → `Some(0)` ;
/// - `(1+r)(1+r+u) > (1+u)/(1−s)` (r > r_max, la victime reverterait) → `None` ;
/// - sinon `Π = x·r·u·(2+r+u) / ((1+r)² + r·u)`.
pub fn profit(x: f64, a: f64, dx: f64, s: f64) -> Option<f64> {
    let is_amount = |v: f64| v.is_finite() && v >= 0.0;
    if !is_amount(x) || x == 0.0 || !is_amount(a) || !is_amount(dx) || s.is_nan() {
        return None;
    }
    if a == 0.0 || dx == 0.0 {
        return Some(0.0);
    }
    let r = a / x;
    let u = dx / x;
    if !within_domain(r, u, s) {
        return None;
    }
    Some(x * r * u * (2.0 + r + u) / ((1.0 + r) * (1.0 + r) + r * u))
}

/// Contrainte de non-revert de l'annexe A : `(1+r)(1+r+u) ≤ (1+u)/(1−s)`.
pub fn within_domain(r: f64, u: f64, s: f64) -> bool {
    (1.0 + r) * (1.0 + r + u) <= (1.0 + u) / (1.0 - s)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normed_edge_cases() {
        // Annexe A, « Cas limites normés ».
        assert_eq!(profit(1000.0, 0.0, 10.0, 0.01), Some(0.0));
        assert_eq!(profit(1000.0, 10.0, 0.0, 0.01), Some(0.0));
        assert_eq!(profit(0.0, 10.0, 10.0, 0.01), None);
        assert_eq!(profit(-5.0, 10.0, 10.0, 0.01), None);
    }

    #[test]
    fn returns_none_when_r_exceeds_r_max() {
        // Cas choisi pour que r_max soit exact en binaire : s = 1/2, u = 1/2.
        // (1+r)(1+r+u) = (1+u)/(1−s) = 3 a pour racine r_max = 1/2 (1,5 × 2 = 3).
        // Swap par swap à la main, x = y = 1024, a = Δx = 512 : l'achat reçoit 1024/3 ;
        // la victime reçoit 512/3, la moitié exacte des 1024/3 qu'elle aurait eus seule ;
        // la revente rend 819,2. Donc Π = 307,2, et un cheveu de plus fait reverter.
        let (x, dx, s) = (1024.0, 512.0, 0.5);
        let at_r_max = profit(x, 512.0, dx, s).unwrap();
        assert!((at_r_max - 307.2).abs() < 1e-9, "Π = {at_r_max}");
        assert_eq!(profit(x, 512.0 * (1.0 + 1e-12), dx, s), None);
        assert_eq!(profit(x, 600.0, dx, s), None);
        // s = 1 %, u = 0,1 % : r_max ≈ s/2 = 0,5 %.
        assert!(profit(1000.0, 4.0, 1.0, 0.01).is_some());
        assert_eq!(profit(1000.0, 6.0, 1.0, 0.01), None);
    }

    #[test]
    fn returns_none_for_inputs_that_are_not_amounts() {
        for bad in [-1.0, f64::NAN, f64::INFINITY] {
            assert_eq!(profit(bad, 10.0, 10.0, 0.5), None, "x = {bad}");
            assert_eq!(profit(1000.0, bad, 10.0, 0.5), None, "a = {bad}");
            assert_eq!(profit(1000.0, 10.0, bad, 0.5), None, "Δx = {bad}");
        }
        assert_eq!(profit(1000.0, 10.0, 10.0, f64::NAN), None);
    }

    #[test]
    fn matches_hand_computed_zero_fee_sandwich() {
        // x = y = 1000, a = Δx = 10, frais nuls. Calcul à la main en entiers sur
        // 18 décimales (fixtures/lab/controle.json) : Π = 0,198000392079984316.
        let pi = profit(1000.0, 10.0, 10.0, 0.5).unwrap();
        assert!((pi - 0.198_000_392_079_984_3).abs() < 1e-12, "Π = {pi}");
    }

    #[test]
    fn control_relation_pi_over_u_is_about_2xr() {
        // Annexe A : pour u → 0 et r ≤ 0,1 %, Π/u ≈ 2xr à moins de 0,2 % ;
        // à r = 1 %, l'écart atteint 1,5 %.
        let (x, u) = (1_000_000.0, 1e-9);
        let gap = |r: f64| {
            let pi = profit(x, r * x, u * x, 0.5).unwrap();
            ((pi / u) / (2.0 * x * r) - 1.0).abs()
        };
        assert!(gap(0.001) < 0.002, "écart {}", gap(0.001));
        assert!((gap(0.01) - 0.015).abs() < 0.001, "écart {}", gap(0.01));
    }
}
