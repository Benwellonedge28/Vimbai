//! Parse and budget the strictly typed wire envelope used by replica signatures.

use std::num::NonZeroUsize;

use serde::{Deserialize, Serialize};
use serde_json::Value;
use vimbai_store::{read::refused, StoreError};

use crate::resource_security::budgets::ByteBudget;

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ReplicaEnvelope {
    algorithm: String,
    key_id: String,
    payload: String,
    signature: String,
}

pub(crate) fn parse(raw: &str, limit: NonZeroUsize) -> Result<Value, StoreError> {
    if !ByteBudget::new(limit).contains(raw.len()) {
        return Err(refused("security.sync.envelope_budget_exhausted"));
    }
    let invalid = || refused("security.sync.invalid_signature_envelope");
    let envelope: ReplicaEnvelope = serde_json::from_str(raw).map_err(|_| invalid())?;
    serde_json::to_value(envelope).map_err(|_| invalid())
}
