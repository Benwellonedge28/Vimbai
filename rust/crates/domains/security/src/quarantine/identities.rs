//! Reject a quarantined actor for the Book's signed operations.

use std::collections::BTreeSet;

use vimbai_store::StoreError;

use crate::foundation::{results, validation::identifier};

pub(super) fn validate(values: &BTreeSet<String>) -> Result<(), StoreError> {
    values
        .iter()
        .try_for_each(|value| identifier(value).map_err(results::invalid))
}

pub(super) fn require_admitted(values: &BTreeSet<String>, actor: &str) -> Result<(), StoreError> {
    if values.contains(actor) {
        return Err(StoreError::Forbidden("security.quarantine.identity".into()));
    }
    Ok(())
}
