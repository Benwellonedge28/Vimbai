//! Preconditions for independently checking the result of a full journal capture.

use serde_json::Value;
use vimbai_store::StoreError;

pub fn verification_complete(report: &Value, captured: usize) -> Result<bool, StoreError> {
    let invalid = || StoreError::Conflict("ledger verification result is inconsistent".into());
    let checked = report["entries_checked"]
        .as_u64()
        .and_then(|value| usize::try_from(value).ok())
        .filter(|checked| *checked <= captured)
        .ok_or_else(invalid)?;
    let valid = report["valid"].as_bool().ok_or_else(invalid)?;
    let no_errors = report["errors"]
        .as_array()
        .map(Vec::is_empty)
        .ok_or_else(invalid)?;
    let complete = checked == captured;
    if valid != no_errors || (valid && !complete) || (!valid && checked == 0) {
        return Err(invalid());
    }
    Ok(complete)
}
