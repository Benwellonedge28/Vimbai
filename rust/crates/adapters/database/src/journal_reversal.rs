//! Bind a protected correction to one stamped original journal.

use serde_json::{json, Value};

use crate::{
    read::{field, refused},
    StoreError,
};

#[derive(Clone)]
pub struct JournalReversalTarget {
    entry_id: String,
    entry_hash: String,
}

impl JournalReversalTarget {
    pub fn from_verified_entry(entry: &Value) -> Result<Self, StoreError> {
        let entry_id = field(entry, "id");
        let entry_hash = field(entry, "entry_hash");
        if entry_id.is_empty() || entry_hash.is_empty() || field(entry, "status") != "posted" {
            return Err(refused(
                "journal reversal requires a stamped original posting",
            ));
        }
        Ok(Self {
            entry_id: entry_id.to_owned(),
            entry_hash: entry_hash.to_owned(),
        })
    }

    pub fn entry_id(&self) -> &str {
        &self.entry_id
    }

    pub fn canonical(&self, posting: &Value) -> Result<Vec<u8>, StoreError> {
        serde_json::to_vec(&json!([
            "vimbai.journal-reversal.v1",
            self.entry_id,
            self.entry_hash,
            posting,
        ]))
        .map_err(|_| refused("journal reversal command cannot be encoded"))
    }

    pub(crate) fn expected_hash(&self) -> &str {
        &self.entry_hash
    }
}
