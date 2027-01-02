//! Building a Merkle root from ordered leaves under RFC 6962. A tree of n leaves splits at the largest power of two below n; no leaf is
//! duplicated to fill a level. The empty tree's root is SHA-256 of nothing.

use sha2::{Digest as _, Sha256};
use vimbai_common::validation::{WorkBudget, WorkCost};

use crate::foundation::errors::LedgerError;
use crate::integrity::merkle::leaf::leaf;
use crate::integrity::merkle::node::node;

fn split(n: usize) -> usize {
    let mut k = 1;
    while k * 2 < n {
        k *= 2;
    }
    k
}

fn hash_range(leaves: &[[u8; 32]]) -> [u8; 32] {
    match leaves.len() {
        0 => Sha256::digest([]).into(),
        1 => leaves[0],
        n => {
            let k = split(n);
            node(&hash_range(&leaves[..k]), &hash_range(&leaves[k..]))
        }
    }
}

/// The root over `data`, each item hashed as a leaf first.
pub fn root_of(data: &[&[u8]], budget: &mut WorkBudget) -> Result<[u8; 32], LedgerError> {
    budget
        .charge(WorkCost {
            work: 2 * data.len() as u64 + 1,
            bytes: 64 * data.len() as u64,
        })
        .map_err(|_| LedgerError::BudgetExhausted)?;
    let leaves: Vec<[u8; 32]> = data.iter().map(|one| leaf(one)).collect();
    Ok(hash_range(&leaves))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::budget;

    #[test]
    fn the_design_vectors_hold() {
        // MRK-01 and MRK-02 of the design.
        assert_eq!(
            hex::encode(root_of(&[], &mut budget()).unwrap()),
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
        assert_eq!(
            hex::encode(root_of(&[b""], &mut budget()).unwrap()),
            "6e340b9cffb37a989ca544e6bb780a2c78901d3fb33738768511a30617afa01d"
        );
        // MRK-04: order matters. MRK-05: three leaves are not four with the last repeated.
        let (a, b, c): (&[u8], &[u8], &[u8]) = (b"a", b"b", b"c");
        assert_ne!(
            root_of(&[a, b], &mut budget()),
            root_of(&[b, a], &mut budget())
        );
        assert_ne!(
            root_of(&[a, b, c], &mut budget()),
            root_of(&[a, b, c, c], &mut budget())
        );
        // Worked out separately with Python's hashlib under RFC 6962: three, four and five leaves.
        let hex_root = |data: &[&[u8]]| hex::encode(root_of(data, &mut budget()).unwrap());
        assert_eq!(
            hex_root(&[a, b, c]),
            "36642e73c2540ab121e3a6bf9545b0a24982cd830eb13d3cd19de3ce6c021ec1"
        );
        assert_eq!(
            hex_root(&[a, b, c, b"d"]),
            "33376a3bd63e9993708a84ddfe6c28ae58b83505dd1fed711bd924ec5a6239f0"
        );
        assert_eq!(
            hex_root(&[a, b, c, b"d", b"e"]),
            "fe14a5426fbd70c0fa73f52342afed0da0bd23c4838662ccf6b88a3070ead97b"
        );
        // Two leaves is one node over the two leaf hashes.
        assert_eq!(
            root_of(&[a, b], &mut budget()).unwrap(),
            node(&leaf(a), &leaf(b))
        );
    }
}
