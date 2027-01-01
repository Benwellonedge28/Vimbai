//! After work runs side by side, what counts is what was committed: the set of entries read back and the operations they came from. The
//! number of calls that said "done" proves nothing; two that report the same count may hold different entries.

use std::collections::BTreeMap;

#[derive(Debug, PartialEq, Eq)]
pub enum RaceResult {
    OneEffectPerOperation,
    Duplicated(Vec<String>),
    Missing(Vec<String>),
}

/// `committed` maps each entry read back to the operation that made it.
pub fn check_race(operations: &[String], committed: &BTreeMap<String, String>) -> RaceResult {
    let mut counts: BTreeMap<&str, usize> = BTreeMap::new();
    for op in committed.values() {
        *counts.entry(op.as_str()).or_default() += 1;
    }
    let duplicated: Vec<String> = counts
        .iter()
        .filter(|(_, n)| **n > 1)
        .map(|(op, _)| (*op).to_owned())
        .collect();
    if !duplicated.is_empty() {
        return RaceResult::Duplicated(duplicated);
    }
    let missing: Vec<String> = operations
        .iter()
        .filter(|op| !counts.contains_key(op.as_str()))
        .cloned()
        .collect();
    if missing.is_empty() {
        RaceResult::OneEffectPerOperation
    } else {
        RaceResult::Missing(missing)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_same_count_can_hide_a_duplicate_and_a_missing_operation() {
        let ops = vec!["op1".to_owned(), "op2".to_owned()];
        let fine = BTreeMap::from([
            ("e1".to_owned(), "op1".to_owned()),
            ("e2".to_owned(), "op2".to_owned()),
        ]);
        assert_eq!(check_race(&ops, &fine), RaceResult::OneEffectPerOperation);
        let twice = BTreeMap::from([
            ("e1".to_owned(), "op1".to_owned()),
            ("e2".to_owned(), "op1".to_owned()),
        ]);
        assert_eq!(
            check_race(&ops, &twice),
            RaceResult::Duplicated(vec!["op1".into()])
        );
    }
}
