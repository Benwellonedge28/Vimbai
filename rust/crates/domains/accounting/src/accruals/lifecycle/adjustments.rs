//! Adjusting an accrual: only the change from the last committed estimate to the newly approved amount is recorded. The
//! original estimate and its period stay as they were.

use vimbai_common::Money;

pub fn delta(last_committed: &Money, approved: &Money) -> Money {
    approved.minus(last_committed)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_change_is_recorded() {
        let money = |text: &str| Money::parse(text).unwrap();
        assert_eq!(delta(&money("100"), &money("130")), money("30"));
        assert_eq!(delta(&money("100"), &money("90")), money("-10"));
    }
}
