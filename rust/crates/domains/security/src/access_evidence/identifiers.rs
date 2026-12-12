//! Independently expected identity of a policy approval.

use serde_json::Value;
use vimbai_store::{read::refused, StoreError};

pub struct ApprovalScope<'a> {
    pub book_id: &'a str,
    pub policy_id: &'a str,
    pub archive_id: &'a str,
}

impl ApprovalScope<'_> {
    pub(crate) fn require_signed_scope(&self, document: &Value) -> Result<(), StoreError> {
        for (field, expected) in [
            ("book_id", self.book_id),
            ("policy_id", self.policy_id),
            ("archive_id", self.archive_id),
        ] {
            if expected.is_empty() || document[field].as_str() != Some(expected) {
                return Err(refused("approval evidence is outside the expected scope"));
            }
        }
        Ok(())
    }
}
