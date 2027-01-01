//! A privacy statement is about the history at one position. The commitment it names must be the one the Book holds there; a statement
//! bound to another commitment is about some other history.

use crate::foundation::errors::LedgerError;
use crate::integrity::hash_chains::Committed;
use crate::integrity::privacy_proofs::public_inputs::PublicInputs;

pub fn check_commitment_binding(
    open: &PublicInputs,
    held: &[Committed],
) -> Result<(), LedgerError> {
    let at = held
        .iter()
        .find(|one| one.sequence == open.at_position)
        .ok_or(LedgerError::IncomparableCut)?;
    if at.digest != open.commitment {
        return Err(LedgerError::ChainBroken {
            sequence: open.at_position,
            why: "the statement names another commitment here".to_owned(),
        });
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::canonicalisation::domain_separation::Purpose;
    use crate::integrity::digest::Digest;

    #[test]
    fn a_statement_bound_to_another_commitment_is_refused() {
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
        assert!(check_commitment_binding(&open, &held).is_ok());
        assert!(check_commitment_binding(
            &PublicInputs {
                commitment: digest(5),
                ..open.clone()
            },
            &held
        )
        .is_err());
        assert!(check_commitment_binding(
            &PublicInputs {
                at_position: 5,
                ..open
            },
            &held
        )
        .is_err());
    }
}
