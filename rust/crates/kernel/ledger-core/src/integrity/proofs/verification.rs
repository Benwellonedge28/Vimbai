//! Checking a proof of either kind. The answer says which kind it was and whether it held; a proof in a format not yet approved is
//! refused, whatever its contents.

use crate::foundation::errors::LedgerError;
use crate::integrity::proofs::consistency::{check_consistency, ConsistencyProof};
use crate::integrity::proofs::inclusion::{check_inclusion, InclusionProof};

pub enum Proof<'a> {
    Inclusion {
        proof: &'a InclusionProof,
        commitment: &'a [u8; 32],
        root: &'a [u8; 32],
    },
    Consistency {
        proof: &'a ConsistencyProof,
        first_root: &'a [u8; 32],
        second_root: &'a [u8; 32],
    },
}

#[derive(Debug, PartialEq, Eq)]
pub enum ProofResult {
    Included(bool),
    Consistent(bool),
}

pub fn check_proof(proof: Proof<'_>) -> Result<ProofResult, LedgerError> {
    match proof {
        Proof::Inclusion {
            proof,
            commitment,
            root,
        } => check_inclusion(proof, commitment, root).map(ProofResult::Included),
        Proof::Consistency {
            proof,
            first_root,
            second_root,
        } => check_consistency(proof, first_root, second_root).map(ProofResult::Consistent),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both_kinds_are_refused_while_no_format_is_approved() {
        let inclusion = InclusionProof {
            version: 1,
            index: 0,
            size: 1,
            path: Vec::new(),
        };
        assert!(check_proof(Proof::Inclusion {
            proof: &inclusion,
            commitment: &[0; 32],
            root: &[0; 32]
        })
        .is_err());
        let consistency = ConsistencyProof {
            version: 1,
            first: 1,
            second: 1,
            path: Vec::new(),
        };
        assert!(check_proof(Proof::Consistency {
            proof: &consistency,
            first_root: &[0; 32],
            second_root: &[0; 32]
        })
        .is_err());
    }
}
