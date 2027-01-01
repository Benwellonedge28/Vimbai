//! Checking copied segments as a whole: each follows the one before in the same ledger, and each holds every place it claims. It reads
//! what was given and says nothing of whether the copy is final.

use std::collections::BTreeSet;

use crate::distributed_contracts::replication::completeness::gaps;
use crate::distributed_contracts::replication::segment_contract::SegmentId;

#[derive(Debug, PartialEq, Eq)]
pub enum ReplicaCheck {
    Whole,
    Gaps(Vec<u64>),
    Disjoint { after: u64, next_starts: u64 },
}

pub fn verify_segments(segments: &[(SegmentId, BTreeSet<u64>)]) -> ReplicaCheck {
    let mut missing = Vec::new();
    for pair in segments.windows(2) {
        if pair[1].0.from != pair[0].0.through + 1 || pair[1].0.book != pair[0].0.book {
            return ReplicaCheck::Disjoint {
                after: pair[0].0.through,
                next_starts: pair[1].0.from,
            };
        }
    }
    for (segment, received) in segments {
        missing.extend(gaps(segment, received));
    }
    if missing.is_empty() {
        ReplicaCheck::Whole
    } else {
        ReplicaCheck::Gaps(missing)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn segments_must_join_and_hold_what_they_claim() {
        let seg = |from, through| SegmentId {
            ledger: "l".into(),
            book: "b".into(),
            from,
            through,
        };
        let full = |from: u64, through: u64| (from..=through).collect::<BTreeSet<_>>();
        assert_eq!(
            verify_segments(&[(seg(1, 3), full(1, 3)), (seg(4, 6), full(4, 6))]),
            ReplicaCheck::Whole
        );
        assert_eq!(
            verify_segments(&[(seg(1, 3), full(1, 3)), (seg(5, 6), full(5, 6))]),
            ReplicaCheck::Disjoint {
                after: 3,
                next_starts: 5
            }
        );
        assert_eq!(
            verify_segments(&[(seg(1, 3), BTreeSet::from([1, 3]))]),
            ReplicaCheck::Gaps(vec![2])
        );
    }
}
