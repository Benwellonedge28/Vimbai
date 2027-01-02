//! A check done earlier counts only while everything it depended on is at the same edition. When any input, policy or record it read
//! moves, every check that depended on it is done again.

use std::collections::BTreeMap;

pub fn to_redo<'a>(
    checks: &'a BTreeMap<String, BTreeMap<String, u64>>,
    now: &BTreeMap<String, u64>,
) -> Vec<&'a str> {
    checks
        .iter()
        .filter(|(_, needs)| needs.iter().any(|(record, at)| now.get(record) != Some(at)))
        .map(|(name, _)| name.as_str())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_checks_that_read_the_moved_record_are_redone() {
        let checks = BTreeMap::from([
            (
                "balance".to_owned(),
                BTreeMap::from([("account:1000".to_owned(), 3)]),
            ),
            (
                "period".to_owned(),
                BTreeMap::from([("period:P".to_owned(), 1)]),
            ),
        ]);
        let now = BTreeMap::from([("account:1000".to_owned(), 4), ("period:P".to_owned(), 1)]);
        assert_eq!(to_redo(&checks, &now), vec!["balance"]);
    }
}
