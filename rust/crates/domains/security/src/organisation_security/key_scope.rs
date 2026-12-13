//! Keep organisation-managed key sets scoped to their individual owning Books.

use vimbai_store::StoreError;

use crate::key_policy::security_domains::KeyDomain;

pub(crate) fn require_organisation(
    domain: &KeyDomain,
    organisation: &str,
) -> Result<(), StoreError> {
    if domain.organisation_id() != Some(organisation) {
        return Err(StoreError::Forbidden(
            "security.keys.outside_owning_organisation".into(),
        ));
    }
    Ok(())
}

pub(crate) fn require_same_book(
    configured: &KeyDomain,
    admitted: &KeyDomain,
) -> Result<(), StoreError> {
    if configured != admitted {
        return Err(StoreError::Forbidden(
            "security.keys.outside_admitted_book".into(),
        ));
    }
    Ok(())
}
