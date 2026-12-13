//! Return a verification summary without the actor, subject or asserted facts.

use serde_json::{json, Value};
use vimbai_store::StoreError;

use super::decision;

pub(super) fn summary(record: &Value, digest: &str, recorded_at: u64) -> Result<Value, StoreError> {
    let (granted, reasons) = decision::outcome(record)?;
    Ok(json!({
        "id": record["id"], "evaluation_mode": "simulation", "authoritative": false,
        "policy_model": record["policy_model"], "granted": granted, "reason_codes": reasons,
        "recorded_at_unix_seconds": recorded_at, "evidence_sha256": digest,
        "evidence_version": record["evidence_version"],
    }))
}
