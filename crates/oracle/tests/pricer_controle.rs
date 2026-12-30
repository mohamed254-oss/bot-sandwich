//! Gate J2 : le pricer contre les 10 cas calculés swap par swap par le gestionnaire.
//! Un écart met la formule en cause : le remonter, ne pas ajuster le pricer.

#![allow(clippy::unwrap_used)] // fichier de tests uniquement

mod common;

use common::{manual_cases, MANUAL_TOL};
use sandwich_core::pricer::profit;

#[test]
fn pricer_matches_the_ten_manual_control_cases() {
    for c in manual_cases() {
        let got = profit(c.x, c.a, c.dx, c.s).unwrap();
        let gap = (got - c.profit).abs();
        assert!(gap <= MANUAL_TOL, "cas {} : écart {gap:e}", c.id);
    }
}
