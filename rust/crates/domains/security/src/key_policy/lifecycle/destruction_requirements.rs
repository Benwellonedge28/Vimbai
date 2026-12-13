//! Determine eligibility to remove a public key from a Book trust configuration.

use vimbai_store::StoreError;

use crate::{
    key_policy::signing_keys::PublicationKey, policies::versioning::epoch::validate_revision,
};

/// The trusted provider uses this inventory only after obtaining it from its retention authority.
pub struct RetentionInventory<'a> {
    pub required_verification_keys: &'a [&'a str],
    pub provider_retention_until: u64,
}

pub(crate) fn require_eligible(
    key: &PublicationKey,
    inventory: RetentionInventory<'_>,
    now: u64,
) -> Result<(), StoreError> {
    if now
        < key
            .lifetime()
            .verify_until
            .max(inventory.provider_retention_until)
    {
        return Err(StoreError::Forbidden(
            "security.keys.verification_retention_active".into(),
        ));
    }
    for required in inventory.required_verification_keys {
        validate_revision(required)?;
        if *required == key.id() {
            return Err(StoreError::Forbidden(
                "security.keys.retained_evidence_requires_key".into(),
            ));
        }
    }
    Ok(())
}
