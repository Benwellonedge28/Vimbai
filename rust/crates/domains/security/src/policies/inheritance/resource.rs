//! Bind an optional signed resource selector to one exact executor-selected resource.

use vimbai_store::{read::refused, StoreError};

use crate::foundation::validation::identifier;

pub(crate) fn validate_target(id: Option<&str>) -> Result<(), StoreError> {
    if let Some(id) = id {
        identifier(id).map_err(|error| refused(error.code()))?;
        if id.contains('*') {
            return Err(refused("security.policy.invalid_resource_selector"));
        }
    }
    Ok(())
}

pub(crate) fn matches_target(selector: Option<&str>, resource: &str) -> bool {
    selector.is_none_or(|id| id == resource)
}
