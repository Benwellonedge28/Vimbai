//! Record privacy-preserving evidence of a replica sequence conflict.

use serde_json::{json, Value};
use vimbai_store::{read::refused, StoreError};

use super::super::transactions::sequence_requirements::SequenceAnchor;

pub fn sequence_conflict(
    expected: &SequenceAnchor,
    received: &SequenceAnchor,
) -> Result<Value, StoreError> {
    if expected == received || expected.lease_digest() != received.lease_digest() {
        return Err(refused(
            "sequence conflict evidence requires different observations for one lease",
        ));
    }
    Ok(json!({
        "code": "offline.sequence_conflict",
        "lease_digest": expected.lease_digest(),
        "retained_sequence": expected.sequence(),
        "retained_digest": expected.submission_digest(),
        "received_sequence": received.sequence(),
        "received_digest": received.submission_digest(),
    }))
}
