//! Enforce durable containment before a replica can reach a protected offline path.

use serde_json::Value;
use vimbai_store::StoreError;

pub(super) fn require_eligible_replica(record: &Value) -> Result<(), StoreError> {
    vimbai_store::sync_device::require_active(record)
        .map_err(|_| super::peer_requirements::not_admitted())
}
