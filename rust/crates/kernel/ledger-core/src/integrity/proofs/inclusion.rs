//! An inclusion proof: that one entry's commitment is a leaf of a Merkle root of a stated size, by the path of siblings. The proof carries
//! its format version, and a version not approved is refused before the path is read.

use crate::foundation::errors::LedgerError;
use crate::integrity::merkle::verification::verify_inclusion;
use crate::integrity::proofs::proof_version::supported;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InclusionProof {
    pub version: u32,
    pub index: u64,
    pub size: u64,
    pub path: Vec<[u8; 32]>,
}

pub fn check_inclusion(
    proof: &InclusionProof,
    commitment: &[u8; 32],
    root: &[u8; 32],
) -> Result<bool, LedgerError> {
    supported(proof.version)?;
    path_holds(proof, commitment, root)
}

pub(crate) fn path_holds(
    proof: &InclusionProof,
    commitment: &[u8; 32],
    root: &[u8; 32],
) -> Result<bool, LedgerError> {
    verify_inclusion(proof.index, proof.size, commitment, &proof.path, root)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::integrity::merkle::construction::root_of;
    use crate::integrity::merkle::verification::inclusion_path;
    use crate::tests::budget;

    #[test]
    fn a_proof_in_an_unapproved_format_is_refused_though_its_path_holds() {
        let commitments: Vec<[u8; 32]> = (0..5u8).map(|i| [i; 32]).collect();
        let data: Vec<&[u8]> = commitments.iter().map(|one| one.as_slice()).collect();
        let root = root_of(&data, &mut budget()).unwrap();
        let proof = InclusionProof {
            version: 1,
            index: 3,
            size: 5,
            path: inclusion_path(&data, 3, &mut budget()).unwrap(),
        };
        assert!(check_inclusion(&proof, &commitments[3], &root).is_err());
        assert_eq!(path_holds(&proof, &commitments[3], &root), Ok(true));
        assert_eq!(path_holds(&proof, &commitments[2], &root), Ok(false));
    }
}
