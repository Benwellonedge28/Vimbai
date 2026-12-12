//! Require recovery approval to use a key independent of the retained checkpoint signer.

use vimbai_store::StoreError;

use crate::cryptographic_policy::{hashing_requirements, provider_requirements};

use super::failure_model::RecoveryFailure;

pub(crate) fn require_distinct_approver(
    spki_der: &[u8],
    checkpoint_signer: &str,
) -> Result<(), StoreError> {
    let key = provider_requirements::verification_key(spki_der)?;
    if hashing_requirements::public_key_id(&key) == checkpoint_signer {
        return Err(RecoveryFailure::UnauthorisedPublication.error());
    }
    Ok(())
}
