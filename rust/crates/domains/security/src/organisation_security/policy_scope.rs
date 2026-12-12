//! Require an organisation-level policy restriction to name the Book's admitted owner.

use vimbai_store::{read::refused, StoreError};

use crate::foundation::validation::identifier;

pub(crate) fn require_same_owner(declared: &str, owning: Option<&str>) -> Result<(), StoreError> {
    identifier(declared).map_err(|error| refused(error.code()))?;
    if owning != Some(declared) {
        return Err(StoreError::Forbidden(
            "security.policy.inherited_organisation_mismatch".into(),
        ));
    }
    Ok(())
}
