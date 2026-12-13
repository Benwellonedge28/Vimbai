//! Bind encrypted provisional evidence to its Book, device and sequence.

use serde_json::json;
use vimbai_store::{read::refused, StoreError};

use crate::key_policy::security_domains::KeyDomain;

pub struct StorageBinding<'a> {
    pub domain: &'a KeyDomain,
    pub actor: &'a str,
    pub device: &'a str,
    pub stream_digest: &'a str,
    pub sequence: u64,
    pub submission_digest: &'a str,
}

impl StorageBinding<'_> {
    pub(super) fn encoded(&self, key: &str) -> Result<Vec<u8>, StoreError> {
        serde_json::to_vec(&json!([
            "vimbai.offline-journal-record.v1",
            self.domain.book_id(),
            self.domain.organisation_id(),
            self.actor,
            self.device,
            self.stream_digest,
            self.sequence,
            self.submission_digest,
            key,
        ]))
        .map_err(|_| refused("security record binding cannot be encoded"))
    }
}
