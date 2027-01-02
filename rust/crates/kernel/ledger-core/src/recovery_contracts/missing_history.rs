//! Which parts of a history are missing. An interval that should hold entries and lacks some names them; an interval known to be empty
//! is complete and says so. The two are never confused.

use std::collections::BTreeSet;

#[derive(Debug, PartialEq, Eq)]
pub enum Interval {
    Complete,
    KnownEmpty,
    Missing(Vec<u64>),
}

pub fn interval(expected: &BTreeSet<u64>, held: &BTreeSet<u64>) -> Interval {
    if expected.is_empty() {
        return Interval::KnownEmpty;
    }
    let missing: Vec<u64> = expected.difference(held).copied().collect();
    if missing.is_empty() {
        Interval::Complete
    } else {
        Interval::Missing(missing)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_missing_entry_and_an_empty_interval_are_different_answers() {
        assert_eq!(
            interval(&BTreeSet::from([1, 2, 3]), &BTreeSet::from([1, 3])),
            Interval::Missing(vec![2])
        );
        assert_eq!(
            interval(&BTreeSet::new(), &BTreeSet::new()),
            Interval::KnownEmpty
        );
        assert_eq!(
            interval(&BTreeSet::from([1]), &BTreeSet::from([1])),
            Interval::Complete
        );
    }
}
