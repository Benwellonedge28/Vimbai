//! Decode an active checkpoint for one exact Book, actor, device and lease.

use serde_json::Value;
use vimbai_store::{read::field, BookScope, StoreError};

use crate::{
    data_protection::storage::rollback_requirements,
    offline_security::transactions::sequence_requirements::SequenceAnchor,
};

use super::conflict_evidence;

pub(crate) fn read_anchor(
    row: &Value,
    id: &str,
    scope: &BookScope,
    device: &str,
    lease: &str,
) -> Result<SequenceAnchor, StoreError> {
    rollback_requirements::require_live_checkpoint(row)
        .map_err(|_| conflict_evidence::checkpoint())?;
    if field(row, "id") != id
        || field(row, "book_id") != scope.book_id
        || field(row, "user_id") != scope.user_id
        || field(row, "device_id") != device
        || field(row, "lease_digest") != lease
    {
        return Err(conflict_evidence::checkpoint());
    }
    let sequence = row["sequence"]
        .as_u64()
        .ok_or_else(conflict_evidence::checkpoint)?;
    SequenceAnchor::from_retained_state(
        lease.to_owned(),
        sequence,
        field(row, "submission_digest").to_owned(),
    )
    .map_err(|_| conflict_evidence::checkpoint())
}
