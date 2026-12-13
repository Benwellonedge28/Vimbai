//! Select the fields exposed by a summary receipt.

use serde_json::{json, Value};
use vimbai_store::StoreError;

pub(super) fn evidence_summary(evidence: &Value) -> Result<Value, StoreError> {
    let invalid = || StoreError::Conflict("security.recovery.invalid_evidence_summary".into());
    let stage = evidence["stage"]
        .as_str()
        .filter(|stage| matches!(*stage, "verified" | "isolated-recovery"))
        .ok_or_else(invalid)?;
    let verified_at = evidence["verified_at"]
        .as_u64()
        .filter(|time| *time > 0)
        .ok_or_else(invalid)?;
    Ok(json!({"stage": stage, "verified_at": verified_at}))
}
