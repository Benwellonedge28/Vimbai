//! A run of a Book's history that starts where a trusted point left off: its first entry follows the anchor, and each entry follows the
//! one before. A segment is checked without the history before the anchor.

use crate::foundation::errors::LedgerError;
use crate::integrity::digest::Digest;
use crate::integrity::hash_chains::Committed;
use crate::integrity::history::predecessor::check_predecessors;

pub fn check_segment(
    anchor_at: u64,
    anchor: Digest,
    segment: &[Committed],
) -> Result<(), LedgerError> {
    let shifted: Vec<Committed> = segment
        .iter()
        .map(|one| Committed {
            sequence: one.sequence - anchor_at,
            ..one.clone()
        })
        .collect();
    if segment.iter().any(|one| one.sequence <= anchor_at) {
        return Err(LedgerError::ChainBroken {
            sequence: anchor_at,
            why: "the segment starts before its anchor".to_owned(),
        });
    }
    check_predecessors(anchor, &shifted)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::integrity::genesis::genesis;
    use crate::integrity::hash_chains::commit_entry;
    use crate::tests::{budget, entry, line, scope};

    #[test]
    fn a_segment_after_a_trusted_point_checks_on_its_own() {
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
        let third = commit_entry(&make("e3"), 3, second.digest, &mut budget()).unwrap();
        assert!(check_segment(1, first.digest, &[second.clone(), third.clone()]).is_ok());
        assert!(check_segment(1, start, &[second, third.clone()]).is_err());
        assert!(check_segment(2, first.digest, &[third]).is_err());
    }
}
