//! What an adjustment would change, kept apart from the original and from whether it was committed. Each movement keeps its exact
//! amount and currency.

use std::collections::BTreeMap;

use vimbai_common::Money;

use crate::model::entry::Entry;
use crate::model::movement::movements;

#[derive(Debug, PartialEq, Eq)]
pub struct ProposedAdjustment {
    pub movements: BTreeMap<(String, String), Money>,
    pub committed_receipt: Option<String>,
}

pub fn proposed(adjustment: &Entry) -> ProposedAdjustment {
    ProposedAdjustment {
        movements: movements(adjustment),
        committed_receipt: None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::{entry, line};

    #[test]
    fn a_proposed_adjustment_is_not_committed_and_keeps_exact_movements() {
        let fix = entry(
            "b",
            "e2",
            vec![
                line("1", "sales", "2.000001", "0"),
                line("2", "cash", "0", "2.000001"),
            ],
        );
        let effect = proposed(&fix);
        assert_eq!(effect.committed_receipt, None);
        assert_eq!(effect.movements.len(), 2);
        assert!(effect
            .movements
            .values()
            .any(|one| *one == Money::parse("2.000001").unwrap()));
    }
}
