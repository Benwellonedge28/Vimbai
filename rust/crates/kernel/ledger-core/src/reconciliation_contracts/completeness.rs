//! Whether a reconciliation covered everything: the records expected and the records seen are compared one by one. Matching totals over
//! partly different sets do not make it complete.

use std::collections::BTreeSet;

#[derive(Debug, PartialEq, Eq)]
pub struct ReconciliationCoverage {
    pub not_seen: Vec<String>,
    pub not_expected: Vec<String>,
}

pub fn coverage(expected: &BTreeSet<String>, seen: &BTreeSet<String>) -> ReconciliationCoverage {
    ReconciliationCoverage {
        not_seen: expected.difference(seen).cloned().collect(),
        not_expected: seen.difference(expected).cloned().collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn swapped_records_are_found_though_the_count_is_the_same() {
        let expected = BTreeSet::from(["a".to_owned(), "b".to_owned()]);
        let seen = BTreeSet::from(["a".to_owned(), "c".to_owned()]);
        assert_eq!(
            coverage(&expected, &seen),
            ReconciliationCoverage {
                not_seen: vec!["b".into()],
                not_expected: vec!["c".into()]
            }
        );
    }
}
