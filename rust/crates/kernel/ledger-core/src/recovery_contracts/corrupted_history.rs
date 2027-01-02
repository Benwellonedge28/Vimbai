//! Walking a recovered history and listing every place that does not verify. The list is the answer; the history is not touched.

use vimbai_common::validation::WorkBudget;

use crate::canonicalisation::verification::verify_encoding;
use crate::integrity::hash_chains::Committed;
use crate::model::entry::Entry;

pub fn damaged_places(history: &[(Entry, Committed)], budget: &mut WorkBudget) -> Vec<u64> {
    history
        .iter()
        .filter(|(entry, committed)| verify_encoding(entry, committed, budget).is_err())
        .map(|(_, committed)| committed.sequence)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::integrity::genesis::genesis;
    use crate::integrity::hash_chains::commit_entry;
    use crate::tests::{budget, entry, line, scope};

    #[test]
    fn every_damaged_place_is_listed_and_the_history_is_left_as_found() {
        let make = |id: &str| {
            entry(
                "b",
                id,
                vec![line("1", "cash", "5", "0"), line("2", "sales", "0", "5")],
            )
        };
        let start = genesis(&scope("b"), &mut budget()).unwrap();
        let first = commit_entry(&make("e1"), 1, start, &mut budget()).unwrap();
        let second = commit_entry(&make("e2"), 2, first.digest, &mut budget()).unwrap();
        let mut history = vec![(make("e1"), first), (make("e2"), second)];
        history[1].0.description = Some("tampered".into());
        let before = history.clone();
        assert_eq!(damaged_places(&history, &mut budget()), vec![2]);
        assert_eq!(history, before);
    }
}
