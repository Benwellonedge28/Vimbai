//! A proof about a segment of history: that the entries from one place to another are consistent with two roots. It speaks for that
//! segment only, never for the history before or after it.

use crate::foundation::errors::LedgerError;
use crate::integrity::proofs::consistency::{check_consistency, ConsistencyProof};

#[derive(Debug, PartialEq, Eq)]
pub struct SegmentProven {
    pub from: u64,
    pub through: u64,
}

pub fn prove_segment(
    proof: &ConsistencyProof,
    first_root: &[u8; 32],
    second_root: &[u8; 32],
) -> Result<Option<SegmentProven>, LedgerError> {
    Ok(
        check_consistency(proof, first_root, second_root)?.then_some(SegmentProven {
            from: proof.first + 1,
            through: proof.second,
        }),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn with_no_proof_format_approved_no_segment_is_proven() {
        let proof = ConsistencyProof {
            version: 1,
            first: 2,
            second: 4,
            path: vec![[0; 32]],
        };
        assert!(prove_segment(&proof, &[0; 32], &[0; 32]).is_err());
    }
}
