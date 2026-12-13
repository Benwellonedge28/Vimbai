//! Hold the exact canonical command before granting a native execution fence.

use std::collections::BTreeSet;

use vimbai_store::StoreError;

use crate::{
    policies::versioning::epoch::validate_revision, transaction_security::replay::request_binding,
};

pub(super) fn validate(values: &BTreeSet<String>) -> Result<(), StoreError> {
    values.iter().try_for_each(|value| validate_revision(value))
}

pub(super) fn require_admitted(
    values: &BTreeSet<String>,
    command: &[u8],
) -> Result<(), StoreError> {
    if !values.is_empty() && values.contains(&request_binding::digest(command)) {
        return Err(StoreError::Forbidden(
            "security.quarantine.transaction".into(),
        ));
    }
    Ok(())
}
