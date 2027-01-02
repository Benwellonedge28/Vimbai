//! A consistency proof: that a tree of m leaves is the first m leaves of a tree of n, so nothing before m was changed or removed. The
//! proof follows RFC 6962 and is checked as RFC 9162 describes; its format version must be approved before it is read.

use vimbai_common::validation::WorkBudget;

use crate::foundation::errors::LedgerError;
use crate::integrity::merkle::construction::root_of;
use crate::integrity::merkle::node::node;
use crate::integrity::proofs::proof_version::supported;

fn split(n: usize) -> usize {
    let mut k = 1;
    while k * 2 < n {
        k *= 2;
    }
    k
}

fn subproof(
    m: usize,
    data: &[&[u8]],
    whole: bool,
    budget: &mut WorkBudget,
) -> Result<Vec<[u8; 32]>, LedgerError> {
    let n = data.len();
    if m == n {
        return Ok(if whole {
            Vec::new()
        } else {
            vec![root_of(data, budget)?]
        });
    }
    let k = split(n);
    let mut out = if m <= k {
        let mut path = subproof(m, &data[..k], whole, budget)?;
        path.push(root_of(&data[k..], budget)?);
        path
    } else {
        let mut path = subproof(m - k, &data[k..], false, budget)?;
        path.push(root_of(&data[..k], budget)?);
        path
    };
    out.shrink_to_fit();
    Ok(out)
}

/// The proof that the first `m` of `data` are the start of all of it.
pub fn consistency_path(
    m: usize,
    data: &[&[u8]],
    budget: &mut WorkBudget,
) -> Result<Vec<[u8; 32]>, LedgerError> {
    if m == 0 || m > data.len() {
        return Err(LedgerError::IncomparableCut);
    }
    subproof(m, data, true, budget)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConsistencyProof {
    pub version: u32,
    pub first: u64,
    pub second: u64,
    pub path: Vec<[u8; 32]>,
}

pub fn check_consistency(
    proof: &ConsistencyProof,
    first_root: &[u8; 32],
    second_root: &[u8; 32],
) -> Result<bool, LedgerError> {
    supported(proof.version)?;
    path_holds(proof, first_root, second_root)
}

pub(crate) fn path_holds(
    proof: &ConsistencyProof,
    first_root: &[u8; 32],
    second_root: &[u8; 32],
) -> Result<bool, LedgerError> {
    let (m, n) = (proof.first, proof.second);
    if m == 0 || m > n {
        return Err(LedgerError::IncomparableCut);
    }
    if m == n {
        return Ok(proof.path.is_empty() && first_root == second_root);
    }
    let mut path = proof.path.clone();
    if m.is_power_of_two() {
        path.insert(0, *first_root);
    }
    let Some((&start, rest)) = path.split_first() else {
        return Ok(false);
    };
    let (mut f, mut s) = (m - 1, n - 1);
    while f & 1 == 1 {
        f >>= 1;
        s >>= 1;
    }
    let (mut fr, mut sr) = (start, start);
    for c in rest {
        if s == 0 {
            return Ok(false);
        }
        if f & 1 == 1 || f == s {
            fr = node(c, &fr);
            sr = node(c, &sr);
            while f & 1 == 0 && f != 0 {
                f >>= 1;
                s >>= 1;
            }
        } else {
            sr = node(&sr, c);
        }
        f >>= 1;
        s >>= 1;
    }
    Ok(fr == *first_root && sr == *second_root && s == 0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::budget;

    #[test]
    fn every_earlier_tree_up_to_twenty_is_shown_consistent_and_a_changed_one_is_not() {
        let data: Vec<Vec<u8>> = (0..20u8).map(|i| vec![i]).collect();
        let all: Vec<&[u8]> = data.iter().map(Vec::as_slice).collect();
        for n in 1..=20 {
            let second = root_of(&all[..n], &mut budget()).unwrap();
            for m in 1..=n {
                let first = root_of(&all[..m], &mut budget()).unwrap();
                let proof = ConsistencyProof {
                    version: 1,
                    first: m as u64,
                    second: n as u64,
                    path: consistency_path(m, &all[..n], &mut budget()).unwrap(),
                };
                assert_eq!(path_holds(&proof, &first, &second), Ok(true), "{m} of {n}");
                if m < n {
                    let mut changed = all[..m].to_vec();
                    changed[0] = b"changed";
                    let other = root_of(&changed, &mut budget()).unwrap();
                    assert_eq!(
                        path_holds(&proof, &other, &second),
                        Ok(false),
                        "changed {m} of {n}"
                    );
                }
            }
        }
        let proof = ConsistencyProof {
            version: 1,
            first: 1,
            second: 1,
            path: Vec::new(),
        };
        assert!(check_consistency(&proof, &[0; 32], &[0; 32]).is_err());
    }
}
