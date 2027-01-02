//! A copied segment says which places it covers; the places actually received are counted apart. A gap between the two is named.

use std::collections::BTreeSet;

use crate::distributed_contracts::replication::segment_contract::SegmentId;

pub fn gaps(segment: &SegmentId, received: &BTreeSet<u64>) -> Vec<u64> {
    (segment.from..=segment.through)
        .filter(|at| !received.contains(at))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_segment_claiming_one_to_five_with_three_missing_names_three() {
        let segment = SegmentId {
            ledger: "l".into(),
            book: "b".into(),
            from: 1,
            through: 5,
        };
        assert_eq!(gaps(&segment, &BTreeSet::from([1, 2, 4, 5])), vec![3]);
    }
}
