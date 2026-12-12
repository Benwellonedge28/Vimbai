//! Require contained organisation policies to name the current owning organisation.

use vimbai_store::StoreError;

use super::policy_scope;

pub(crate) fn validate(suspended: Option<&str>, owner: Option<&str>) -> Result<(), StoreError> {
    if let Some(suspended) = suspended {
        policy_scope::require_same_owner(suspended, owner)?;
    }
    Ok(())
}

pub(crate) fn require_active(
    suspended: Option<&str>,
    owner: Option<&str>,
) -> Result<(), StoreError> {
    validate(suspended, owner)?;
    if suspended.is_some() {
        return Err(StoreError::Forbidden(
            "security.quarantine.organisation".into(),
        ));
    }
    Ok(())
}
