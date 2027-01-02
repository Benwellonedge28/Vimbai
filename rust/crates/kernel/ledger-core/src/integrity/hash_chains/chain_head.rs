//! The head of a Book's chain: the last commitment and how many entries lead to it. A head is read from a verified walk, never taken on
//! someone's word.

use crate::integrity::digest::Digest;
use crate::integrity::hash_chains::verification::ChainVerified;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ChainHead {
    pub entries: u64,
    pub digest: Digest,
}

pub fn head_of(walk: &ChainVerified) -> ChainHead {
    ChainHead {
        entries: walk.entries,
        digest: walk.head.digest,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::integrity::genesis::genesis;
    use crate::integrity::hash_chains::{commit_entry, verify_chain};
    use crate::tests::{budget, entry, line, scope};

    #[test]
    fn the_head_is_the_last_commitment_of_a_verified_walk() {
        let one = entry(
            "b",
            "e1",
            vec![line("1", "cash", "5", "0"), line("2", "sales", "0", "5")],
        );
        let start = genesis(&scope("b"), &mut budget()).unwrap();
        let committed = commit_entry(&one, 1, start, &mut budget()).unwrap();
        let walk = verify_chain(&scope("b"), &[(one, committed.clone())], &mut budget())
            .unwrap()
            .unwrap();
        assert_eq!(
            head_of(&walk),
            ChainHead {
                entries: 1,
                digest: committed.digest
            }
        );
    }
}
