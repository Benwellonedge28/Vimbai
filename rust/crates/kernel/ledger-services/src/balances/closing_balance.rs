//! A closing balance: the opening and every movement, exactly. A closing someone else kept is checked against it by the ledger kernel.

use vimbai_common::Money;
use vimbai_ledger_core::balance_integrity::closing_balance::{check_closing, Closing};

pub fn closing(opening: &Money, movements: &[Money]) -> Money {
    opening.plus(&Money::sum(movements))
}

/// A kept closing checked against its opening and movements, when both were read over the same period and every movement was read.
pub fn check(
    opening: &Money,
    movements: &[Money],
    kept: &Money,
    same_period: bool,
    complete: bool,
) -> Closing {
    check_closing(opening, movements, kept, same_period, complete)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_kept_closing_is_checked_by_the_kernel() {
        let m = |text: &str| Money::parse(text).unwrap();
        assert_eq!(
            check(&m("10"), &[m("5")], &m("15"), true, true),
            Closing::Agrees
        );
        assert!(matches!(
            check(&m("10"), &[m("5")], &m("16"), true, true),
            Closing::Differs { .. }
        ));
        assert_eq!(
            check(&m("10"), &[m("5")], &m("15"), true, false),
            Closing::NotComparable
        );
    }
}
