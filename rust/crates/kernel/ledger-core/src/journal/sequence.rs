//! The order entries were recorded in a Book: positions one, two, three and on. A position held back on purpose is named as reserved; any
//! other missing position is a gap, kept visible, never closed up.

use std::collections::BTreeSet;

#[derive(Debug, PartialEq, Eq)]
pub struct SequenceReport {
    pub reserved: Vec<u64>,
    pub gaps: Vec<u64>,
}

pub fn read_sequence(positions: &BTreeSet<u64>, reserved: &BTreeSet<u64>) -> SequenceReport {
    let top = positions.iter().chain(reserved).copied().max().unwrap_or(0);
    let mut report = SequenceReport {
        reserved: Vec::new(),
        gaps: Vec::new(),
    };
    for at in 1..=top {
        if positions.contains(&at) {
            continue;
        }
        if reserved.contains(&at) {
            report.reserved.push(at);
        } else {
            report.gaps.push(at);
        }
    }
    report
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_reserved_position_is_not_a_gap_and_a_missing_one_is() {
        let report = read_sequence(&BTreeSet::from([1, 2, 5]), &BTreeSet::from([3]));
        assert_eq!(
            report,
            SequenceReport {
                reserved: vec![3],
                gaps: vec![4]
            }
        );
    }
}
