//! A verified, bounded authority grant for an offline replica.

use serde::Deserialize;

use super::scope::{JournalOperation, LeaseScope};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Document {
    #[serde(rename = "kind")]
    pub(super) _kind: String,
    pub(super) scope: LeaseScope,
    pub(super) device_key_id: String,
    pub(super) policy_revision: String,
    pub(super) revocation_epoch: String,
    pub(super) starts_at: u64,
    pub(super) expires_at: u64,
    pub(super) maximum_sequence: u64,
}

pub struct VerifiedLease {
    pub(super) document: Document,
    pub(super) digest: String,
}

impl VerifiedLease {
    pub fn digest(&self) -> &str {
        &self.digest
    }
    pub fn book_id(&self) -> &str {
        &self.document.scope.book_id
    }
    pub fn organisation_id(&self) -> Option<&str> {
        self.document.scope.organisation_id.as_deref()
    }
    pub fn actor_id(&self) -> &str {
        &self.document.scope.actor_id
    }
    pub fn device_id(&self) -> &str {
        &self.document.scope.device_id
    }
    pub fn device_key_id(&self) -> &str {
        &self.document.device_key_id
    }
    pub fn policy_revision(&self) -> &str {
        &self.document.policy_revision
    }
    pub fn revocation_epoch(&self) -> &str {
        &self.document.revocation_epoch
    }
    pub fn starts_at(&self) -> u64 {
        self.document.starts_at
    }
    pub fn expires_at(&self) -> u64 {
        self.document.expires_at
    }
    pub fn maximum_sequence(&self) -> u64 {
        self.document.maximum_sequence
    }

    pub fn permits(&self, operation: JournalOperation) -> bool {
        self.document.scope.permits(operation)
    }
}
