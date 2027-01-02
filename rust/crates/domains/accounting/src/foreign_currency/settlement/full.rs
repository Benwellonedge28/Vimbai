//! Full settlement: an exposure is closed only when the accepted applications clear its original-currency balance and the
//! linked journal effect is confirmed.

use vimbai_common::Money;

pub fn closed(remaining_original: &Money, journal_confirmed: bool) -> bool {
    remaining_original.is_zero() && journal_confirmed
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_cleared_balance_needs_a_confirmed_journal() {
        assert!(!closed(&Money::zero(), false));
        assert!(closed(&Money::zero(), true));
        assert!(!closed(&Money::parse("0.01").unwrap(), true));
    }
}
