//! Reject device revocation and restoration isolation before admitting a replica.

use serde_json::Value;
use vimbai_store::StoreError;

pub(super) fn require_active(record: &Value) -> Result<(), StoreError> {
    super::quarantine_requirements::require_eligible_replica(record)
}
