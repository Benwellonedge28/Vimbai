//! Check that a native snapshot contains distinct records owned by its admitted Book.

use std::collections::BTreeSet;

use serde_json::Value;
use vimbai_store::{read::field, BookScope, StoreError};

use crate::enforcement::record_disclosure;

pub fn require_unique_rows(scope: &BookScope, rows: &[(String, Value)]) -> Result<(), StoreError> {
    let mut seen = BTreeSet::new();
    for (kind, row) in rows {
        record_disclosure::require_scoped(scope, row)?;
        if !seen.insert((kind.as_str(), field(row, "id"))) {
            return Err(StoreError::Conflict(
                "protected disclosure has duplicate records".into(),
            ));
        }
    }
    Ok(())
}
