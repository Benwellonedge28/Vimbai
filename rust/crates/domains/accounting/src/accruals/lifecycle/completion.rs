//! Completing an accrual: only when nothing is left unreleased and every linked posting's outcome is known. Nothing left
//! with a posting of unknown outcome stays pending.

use vimbai_common::Money;

#[derive(Debug, PartialEq, Eq)]
pub enum Completion {
    Complete,
    Pending,
    Open,
}

pub fn complete(unreleased: &Money, outcomes_known: bool) -> Completion {
    match (unreleased.is_zero(), outcomes_known) {
        (true, true) => Completion::Complete,
        (true, false) => Completion::Pending,
        (false, _) => Completion::Open,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_unknown_posting_keeps_it_pending() {
        assert_eq!(complete(&Money::zero(), false), Completion::Pending);
        assert_eq!(complete(&Money::zero(), true), Completion::Complete);
        assert_eq!(
            complete(&Money::parse("5").unwrap(), true),
            Completion::Open
        );
    }
}
