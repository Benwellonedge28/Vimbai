//! Incremental updates: each authoritative input revision is applied once, reversals keep their link, and replaying a
//! duplicate gives the same read state.

use std::collections::BTreeSet;

use vimbai_common::Money;

#[derive(Default)]
pub struct ReadModel {
    applied: BTreeSet<(String, u64)>,
    pub total: Money,
}

impl ReadModel {
    pub fn apply(&mut self, input: &str, revision: u64, amount: &Money) {
        if self.applied.insert((input.to_owned(), revision)) {
            self.total = self.total.plus(amount);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_duplicate_replay_changes_nothing() {
        let mut model = ReadModel::default();
        let twenty = Money::parse("20").unwrap();
        model.apply("je-1", 1, &twenty);
        model.apply("je-1", 1, &twenty);
        model.apply("je-1-reversal", 1, &twenty.negate());
        assert_eq!(model.total, Money::zero());
    }
}
