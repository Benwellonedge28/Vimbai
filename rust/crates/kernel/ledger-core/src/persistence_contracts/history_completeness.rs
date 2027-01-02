//! Whether a store holds all of a Book's history up to a point: every place either holds an entry or is reserved on record. Any other
//! empty place is missing, and the history is not complete.

use std::collections::BTreeSet;

use crate::journal::sequence::{read_sequence, SequenceReport};

pub fn complete_through(
    positions: &BTreeSet<u64>,
    reserved: &BTreeSet<u64>,
    through: u64,
) -> Result<(), SequenceReport> {
    let held: BTreeSet<u64> = positions
        .iter()
        .copied()
        .filter(|at| *at <= through)
        .collect();
    let mut report = read_sequence(&held, reserved);
    report.gaps.extend(
        (held.last().copied().unwrap_or(0) + 1..=through).filter(|at| !reserved.contains(at)),
    );
    if report.gaps.is_empty() {
        Ok(())
    } else {
        Err(report)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_reserved_place_is_not_missing_and_an_empty_one_is() {
        assert!(complete_through(&BTreeSet::from([1, 2, 4]), &BTreeSet::from([3]), 4).is_ok());
        assert_eq!(
            complete_through(&BTreeSet::from([1, 2]), &BTreeSet::new(), 4)
                .unwrap_err()
                .gaps,
            vec![3, 4]
        );
    }
}
