//! Reject proposals whose policy has been superseded or retired.

use serde_json::Value;
use vimbai_store::{read::flag, StoreError};
use crate::policies::versioning::revision::policy_revision;

pub(super) fn require_current(current: &Value, expected: &str) -> Result<(), StoreError> {
    if policy_revision(current) != expected || flag(current, "retired") {
        return Err(StoreError::Conflict("policy revision changed".into()));
    }
    Ok(())
}
