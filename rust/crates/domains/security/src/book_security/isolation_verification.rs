//! Enforce the Book scope and selected record kinds on report disclosure.

use serde_json::Value;
use vimbai_store::{protected_reporting::ReportRead, BookScope, StoreError};

use crate::verification::isolation_verification;

pub(crate) fn require_snapshot(
    scope: &BookScope,
    read: ReportRead<'_>,
    rows: &[(String, Value)],
) -> Result<(), StoreError> {
    isolation_verification::require_unique_rows(scope, rows)?;
    for (kind, _) in rows {
        if !read.accepts_kind(kind)? {
            return Err(StoreError::Conflict(
                "protected snapshot returned a record outside its dataset".into(),
            ));
        }
    }
    Ok(())
}
