//! Check returned rows still bind to the admitted Book and exact record.

use serde_json::Value;
use vimbai_store::{read::field, BookScope, StoreError};

pub(crate) fn require_scoped(scope: &BookScope, row: &Value) -> Result<(), StoreError> {
    if field(row, "book_id") != scope.book_id || field(row, "id").is_empty() {
        return Err(invalid());
    }
    Ok(())
}

pub(crate) fn journal_line(
    scope: &BookScope,
    journal: &str,
    line: &Value,
) -> Result<(), StoreError> {
    require_scoped(scope, line)?;
    if field(line, "entry_id") != journal {
        return Err(invalid());
    }
    Ok(())
}

fn invalid() -> StoreError {
    StoreError::Conflict("protected ledger record failed scope verification".into())
}
