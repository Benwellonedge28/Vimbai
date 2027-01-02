//! Proving one leaf is in a tree: the path of sibling hashes from the leaf to the root, under RFC 6962 (checked as RFC 9162 describes). A
//! path longer than the tree's height is refused before any hashing; a node offered as a leaf does not verify.

use crate::foundation::errors::LedgerError;
use crate::integrity::merkle::construction::root_of;
use crate::integrity::merkle::leaf::leaf;
use crate::integrity::merkle::node::node;
use vimbai_common::validation::WorkBudget;

fn split(n: usize) -> usize {
    let mut k = 1;
    while k * 2 < n {
        k *= 2;
    }
    k
}

/// The inclusion path for leaf `index` among `data`, nearest sibling first.
pub fn inclusion_path(
    data: &[&[u8]],
    index: usize,
    budget: &mut WorkBudget,
) -> Result<Vec<[u8; 32]>, LedgerError> {
    if index >= data.len() {
        return Err(LedgerError::IncomparableCut);
    }
    if data.len() == 1 {
        return Ok(Vec::new());
    }
    let k = split(data.len());
    let (mut path, sibling) = if index < k {
        (
            inclusion_path(&data[..k], index, budget)?,
            root_of(&data[k..], budget)?,
        )
    } else {
        (
            inclusion_path(&data[k..], index - k, budget)?,
            root_of(&data[..k], budget)?,
        )
    };
    path.push(sibling);
    Ok(path)
}

pub fn verify_inclusion(
    index: u64,
    size: u64,
    data: &[u8],
    path: &[[u8; 32]],
    root: &[u8; 32],
) -> Result<bool, LedgerError> {
    if index >= size {
        return Err(LedgerError::IncomparableCut);
    }
    let height = 64 - (size - 1).leading_zeros() as usize;
    if path.len() > height {
        return Err(LedgerError::Unreadable {
            what: "a path no longer than the tree is high",
            said: path.len().to_string(),
        });
    }
    let (mut f, mut s) = (index, size - 1);
    let mut r = leaf(data);
    for sibling in path {
        if s == 0 {
            return Ok(false);
        }
        if f & 1 == 1 || f == s {
            r = node(sibling, &r);
            while f & 1 == 0 && f != 0 {
                f >>= 1;
                s >>= 1;
            }
        } else {
            r = node(&r, sibling);
        }
        f >>= 1;
        s >>= 1;
    }
    Ok(s == 0 && r == *root)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::budget;

    #[test]
    fn every_leaf_of_every_size_up_to_twenty_proves_and_a_node_as_a_leaf_does_not() {
        let data: Vec<Vec<u8>> = (0..20u8).map(|i| vec![i]).collect();
        for n in 1..=20 {
            let all: Vec<&[u8]> = data[..n].iter().map(Vec::as_slice).collect();
            let root = root_of(&all, &mut budget()).unwrap();
            for i in 0..n {
                let path = inclusion_path(&all, i, &mut budget()).unwrap();
                assert_eq!(
                    verify_inclusion(i as u64, n as u64, all[i], &path, &root),
                    Ok(true),
                    "leaf {i} of {n}"
                );
                assert_eq!(
                    verify_inclusion(i as u64, n as u64, b"other", &path, &root),
                    Ok(false)
                );
            }
        }
        // MRK-06: the node over leaves 0 and 1, offered as a leaf of the four-leaf tree, does not verify.
        let four: Vec<&[u8]> = data[..4].iter().map(Vec::as_slice).collect();
        let root = root_of(&four, &mut budget()).unwrap();
        let inner = node(&leaf(four[0]), &leaf(four[1]));
        let path = vec![node(&leaf(four[2]), &leaf(four[3]))];
        assert_eq!(verify_inclusion(0, 2, &inner, &path, &root), Ok(false));
        assert!(verify_inclusion(0, 4, four[0], &[[0; 32]; 3], &root).is_err());
    }
}
