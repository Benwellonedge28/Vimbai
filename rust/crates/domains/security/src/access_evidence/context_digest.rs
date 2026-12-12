//! Bind the complete attempt and its synthetic facts to the stored scope.

use serde_json::{json, Value};
use vimbai_common::hash::sha256_hex;
use vimbai_store::{BookScope, StoreError};

use crate::policies::versioning::epoch::validate_revision;

use super::{actor, decision, subject};

const VERSION: &str = "vimbai.security-simulation-evidence.v1";

pub(super) fn seal(
    scope: &BookScope,
    fields: &mut Value,
    recorded_at: u64,
) -> Result<(), StoreError> {
    if recorded_at == 0 || actor::recorded_actor(fields) != Some(scope.user_id.as_str()) {
        return Err(damaged());
    }
    fields["evidence_version"] = json!(VERSION);
    fields["recorded_at_unix_seconds"] = json!(recorded_at);
    subject::require_stored(fields)?;
    decision::outcome(fields)?;
    fields["evidence_sha256"] = json!(digest(scope, fields));
    Ok(())
}

pub(super) fn verify<'a>(
    scope: &BookScope,
    requested_id: &str,
    organisation: Option<&str>,
    row: &'a Value,
) -> Result<&'a str, StoreError> {
    if row.get("evidence_version").is_none() && row.get("evidence_sha256").is_none() {
        return Err(StoreError::Conflict(
            "security.evidence.unsealed_historical_attempt".into(),
        ));
    }
    if row.get("evidence_organisation_id") != Some(&json!(organisation)) {
        return Err(StoreError::NotFound);
    }
    if row["evidence_version"] != VERSION
        || row["id"] != requested_id
        || actor::recorded_actor(row) != Some(scope.user_id.as_str())
    {
        return Err(damaged());
    }
    let held = row["evidence_sha256"].as_str().ok_or_else(damaged)?;
    if held != digest(scope, row) {
        return Err(damaged());
    }
    subject::require_stored(row)?;
    Ok(held)
}

/// Compare the summary with a digest kept outside the evidence store.
pub(super) fn require_retained(verified_digest: &str, retained: &str) -> Result<(), StoreError> {
    validate_revision(retained)?;
    if verified_digest != retained {
        return Err(damaged());
    }
    Ok(())
}

fn digest(scope: &BookScope, fields: &Value) -> String {
    let material = json!([
        VERSION,
        scope.book_id,
        scope.user_id,
        fields["evidence_organisation_id"],
        fields["id"],
        fields["actor_user_id"],
        fields["subject_user_id"],
        fields["resource"],
        fields["policy_id"],
        fields["policy_ids"],
        fields["policy_revisions"],
        fields["policy_model"],
        fields["evaluation_mode"],
        fields["user_roles"],
        fields["user_clearance"],
        fields["mfa_verified"],
        fields["source_ip"],
        fields["granted"],
        fields["timestamp"],
        fields["recorded_at_unix_seconds"],
        fields["reason"],
        fields["reason_codes"],
    ]);
    sha256_hex(material.to_string().as_bytes())
}

pub(super) fn damaged() -> StoreError {
    StoreError::Conflict("security.evidence.attempt_integrity_mismatch".into())
}
