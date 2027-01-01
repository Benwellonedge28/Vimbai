//! A document at one revision, with a digest of its content, so an approval can be tied to exactly what was reviewed.

use serde_json::{json, Value};
use vimbai_ledger_core::hash_chain::compute_entry_hash;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DocumentRevision {
    pub revision: u64,
    pub digest: String,
}

pub fn digest(content: &Value) -> String {
    compute_entry_hash("", &json!({ "document": content })).unwrap_or_default()
}

impl DocumentRevision {
    pub fn of(revision: u64, content: &Value) -> Self {
        Self {
            revision,
            digest: digest(content),
        }
    }
}
