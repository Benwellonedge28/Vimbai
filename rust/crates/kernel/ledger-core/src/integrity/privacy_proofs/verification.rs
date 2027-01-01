//! Checking a privacy proof: the statement must be bound to the commitment the Book holds, and then the provider checks the proof. With no
//! provider approved, a well-bound statement is still unproven.

use crate::foundation::errors::LedgerError;
use crate::integrity::hash_chains::Committed;
use crate::integrity::privacy_proofs::commitment_binding::check_commitment_binding;
use crate::integrity::privacy_proofs::provider_contract::ProofProvider;
use crate::integrity::privacy_proofs::public_inputs::PublicInputs;
use crate::integrity::privacy_proofs::statement::ProofStanding;

pub fn verify_privacy_proof(
    open: &PublicInputs,
    held: &[Committed],
    provider: &dyn ProofProvider,
    proof: &[u8],
) -> Result<ProofStanding, LedgerError> {
    check_commitment_binding(open, held)?;
    Ok(provider.check(open, proof))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::canonicalisation::domain_separation::Purpose;
    use crate::integrity::digest::Digest;
    use crate::integrity::privacy_proofs::provider_contract::NoApprovedProvider;

    #[test]
    fn a_bound_statement_stays_unproven_and_an_unbound_one_is_refused() {
        let digest = |byte| Digest {
            purpose_code: Purpose::Journal.code(),
            bytes: [byte; 32],
        };
        let held = [Committed {
            sequence: 4,
            predecessor: digest(0),
            digest: digest(4),
        }];
        let open = PublicInputs {
            book: "b".into(),
            at_position: 4,
            commitment: digest(4),
        };
        assert_eq!(
            verify_privacy_proof(&open, &held, &NoApprovedProvider, b"proof"),
            Ok(ProofStanding::Unproven)
        );
        assert!(verify_privacy_proof(
            &PublicInputs {
                commitment: digest(9),
                ..open
            },
            &held,
            &NoApprovedProvider,
            b"proof"
        )
        .is_err());
    }
}
