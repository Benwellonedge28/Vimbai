//! Contain an incompatible provisional command without quarantining its Book.

use serde_json::{json, Value};

use super::super::{
    permissions::lease::VerifiedLease, transactions::provisional_evidence::ProvisionalJournal,
};

#[derive(Clone, Copy)]
pub enum QuarantineReason {
    AuthorityChanged,
    DeviceRevoked,
    SequenceConflict,
}

impl QuarantineReason {
    pub fn code(self) -> &'static str {
        match self {
            Self::AuthorityChanged => "offline.authority_changed",
            Self::DeviceRevoked => "offline.device_revoked",
            Self::SequenceConflict => "offline.sequence_conflict",
        }
    }
}

pub fn submission_quarantine(
    lease: &VerifiedLease,
    journal: &ProvisionalJournal,
    reason: QuarantineReason,
) -> Option<Value> {
    let anchor = journal.anchor();
    if lease.digest() != anchor.lease_digest() {
        return None;
    }
    Some(json!({
        "scope": "offline_submission",
        "book_id": lease.book_id(),
        "lease_digest": lease.digest(),
        "submission_digest": anchor.submission_digest(),
        "sequence": anchor.sequence(),
        "reason": reason.code(),
    }))
}
