//! Reject a named replica integration under the current signed containment policy.

use std::collections::BTreeSet;

use vimbai_store::StoreError;

use crate::foundation::{results, validation::identifier};

pub(super) fn validate(values: &BTreeSet<String>) -> Result<(), StoreError> {
    values
        .iter()
        .try_for_each(|value| identifier(value).map_err(results::invalid))
}

pub(super) fn require_admitted(values: &BTreeSet<String>, peer: &str) -> Result<(), StoreError> {
    identifier(peer).map_err(results::invalid)?;
    if values.contains(peer) {
        return Err(StoreError::Forbidden(
            "security.quarantine.integration".into(),
        ));
    }
    Ok(())
}
