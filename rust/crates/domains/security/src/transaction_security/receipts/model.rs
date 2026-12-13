//! Report a globally recorded effect only after the journal returns a commit receipt.

use serde::{Deserialize, Serialize};

#[derive(Serialize)]
pub struct ConfirmedOfflineJournal {
    pub id: String,
    pub sequence: u64,
    pub submission_digest: String,
    pub journal_id: String,
    pub journal_hash: String,
    #[serde(skip)]
    pub(crate) signed_scope: ReceiptDocument,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct ReceiptDocument {
    pub(crate) kind: String,
    pub(crate) id: String,
    pub(crate) book_id: String,
    pub(crate) organisation_id: Option<String>,
    pub(crate) actor_id: String,
    pub(crate) device_id: String,
    pub(crate) lease_digest: String,
    pub(crate) sequence: u64,
    pub(crate) submission_digest: String,
    pub(crate) journal_id: String,
    pub(crate) journal_hash: String,
    pub(crate) committed_at_micros: i64,
}
