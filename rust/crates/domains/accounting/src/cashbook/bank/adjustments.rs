//! Cashbook bank adjustments: an adjustment keeps its link to the statement item it explains and is a proposal until the
//! ledger posts it.

pub use crate::reconciliation::bank::adjustments::{propose, Proposal};

#[cfg(test)]
mod tests {
    use super::*;
    use vimbai_common::Money;

    #[test]
    fn an_adjustment_is_proposed_not_posted() {
        assert!(
            !propose(&Money::parse("1.5").unwrap(), Some("card fee on s1"))
                .unwrap()
                .posted
        );
    }
}
