//! A reconciliation is checked for identity, amount, coverage and open exceptions, each apart. A zero difference does not hide a record
//! that was never seen.

use vimbai_common::Money;

#[derive(Debug, PartialEq, Eq)]
pub struct ReconciliationCheck {
    pub difference: Money,
    pub not_seen: Vec<String>,
    pub open_exceptions: usize,
}

impl ReconciliationCheck {
    pub fn settled(&self) -> bool {
        self.difference.is_zero() && self.not_seen.is_empty() && self.open_exceptions == 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_zero_difference_with_a_record_unseen_is_not_settled() {
        let check = ReconciliationCheck {
            difference: Money::zero(),
            not_seen: vec!["e3".into()],
            open_exceptions: 0,
        };
        assert!(!check.settled());
        assert!(ReconciliationCheck {
            not_seen: Vec::new(),
            ..check
        }
        .settled());
    }
}
