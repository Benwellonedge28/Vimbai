//! What a proof provider must offer: its name, the version of its proof system and a way to check a proof against a statement's open
//! part. No provider is approved, so the only provider here refuses every proof.

use crate::integrity::privacy_proofs::public_inputs::PublicInputs;
use crate::integrity::privacy_proofs::statement::ProofStanding;

pub trait ProofProvider {
    fn name(&self) -> &str;
    fn version(&self) -> u32;
    fn check(&self, open: &PublicInputs, proof: &[u8]) -> ProofStanding;
}

/// The stand-in until a provider is approved: every proof stays unproven.
pub struct NoApprovedProvider;

impl ProofProvider for NoApprovedProvider {
    fn name(&self) -> &str {
        "none approved"
    }

    fn version(&self) -> u32 {
        0
    }

    fn check(&self, _open: &PublicInputs, _proof: &[u8]) -> ProofStanding {
        ProofStanding::Unproven
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::canonicalisation::domain_separation::Purpose;
    use crate::integrity::digest::Digest;

    #[test]
    fn with_no_approved_provider_nothing_is_proven() {
        let open = PublicInputs {
            book: "b".into(),
            at_position: 1,
            commitment: Digest {
                purpose_code: Purpose::Journal.code(),
                bytes: [0; 32],
            },
        };
        assert_eq!(
            NoApprovedProvider.check(&open, b"anything"),
            ProofStanding::Unproven
        );
    }
}
