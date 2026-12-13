//! Confirm an admitted replica submission inside the authoritative journal transaction.

use serde_json::{json, Value};
use vimbai_common::hash::sha256_hex;

use crate::{
    journal_admission::JournalRecordFence,
    journal_security::evidence_changed,
    read::{field, refused},
    BookScope, RecordKind, StoreError, OFFLINE_CONFIRMATION, OFFLINE_CONFIRMATION_HEAD,
};

/// Exact confirmation fields captured from a separately retained, verified receipt.
pub struct RetainedConfirmation {
    pub receipt_id: String,
    pub sequence: u64,
    pub submission_digest: String,
    pub journal_id: String,
    pub journal_hash: String,
    pub committed_at_micros: i64,
}

pub struct OfflineConfirmation {
    lease: String,
    sequence: u64,
    submission: String,
    previous: Option<String>,
    device: JournalRecordFence,
    retained: Option<RetainedConfirmation>,
}

impl OfflineConfirmation {
    pub fn from_verified_submission(
        scope: &BookScope,
        lease: String,
        sequence: u64,
        submission: String,
        previous: Option<String>,
        device: JournalRecordFence,
    ) -> Result<Self, StoreError> {
        if !digest(&lease)
            || !digest(&submission)
            || sequence == 0
            || (sequence == 1) != previous.is_none()
            || previous.as_deref().is_some_and(|value| !digest(value))
            || device.kind() != crate::SYNC_DEVICE
            || device.book_id() != Some(scope.book_id.as_str())
        {
            return Err(refused("invalid offline confirmation precondition"));
        }
        Ok(Self {
            lease,
            sequence,
            submission,
            previous,
            device,
            retained: None,
        })
    }

    pub fn with_retained_confirmation(
        mut self,
        scope: &BookScope,
        retained: RetainedConfirmation,
    ) -> Result<Self, StoreError> {
        if self.device.book_id() != Some(scope.book_id.as_str())
            || retained.receipt_id
                != receipt_id(scope, self.device.id(), &self.lease, retained.sequence)
            || retained.sequence == 0
            || !digest(&retained.submission_digest)
            || !digest(&retained.journal_hash)
            || retained.journal_id.is_empty()
            || retained.committed_at_micros <= 0
        {
            return Err(checkpoint_rollback());
        }
        self.retained = Some(retained);
        Ok(self)
    }

    fn require_retained_confirmation(
        &self,
        scope: &BookScope,
        read: &mut impl FnMut(&str, Option<&str>, &str) -> Result<Option<Value>, StoreError>,
    ) -> Result<(), StoreError> {
        let Some(retained) = &self.retained else {
            return Ok(());
        };
        let book = Some(scope.book_id.as_str());
        let device = self.device.id();
        let address = head_id(scope, device, &self.lease);
        let head = read(OFFLINE_CONFIRMATION_HEAD.label, book, &address)?
            .ok_or_else(checkpoint_rollback)?;
        let sequence = head["sequence"].as_u64().ok_or_else(checkpoint_rollback)?;
        if head.get("restored").is_some()
            || !self.scope_matches(scope, &head)
            || field(&head, "id") != address
            || sequence < retained.sequence
            || field(&head, "receipt_id") != receipt_id(scope, device, &self.lease, sequence)
            || (sequence == retained.sequence
                && field(&head, "submission_digest") != retained.submission_digest)
        {
            return Err(checkpoint_rollback());
        }
        let receipt = read(OFFLINE_CONFIRMATION.label, book, &retained.receipt_id)?
            .ok_or_else(checkpoint_rollback)?;
        if receipt.get("restored").is_some()
            || !self.scope_matches(scope, &receipt)
            || field(&receipt, "id") != retained.receipt_id
            || receipt["sequence"].as_u64() != Some(retained.sequence)
            || field(&receipt, "submission_digest") != retained.submission_digest
            || field(&receipt, "journal_id") != retained.journal_id
            || field(&receipt, "journal_hash") != retained.journal_hash
            || receipt
                .get("committed_at_micros")
                .is_some_and(|time| time.as_i64() != Some(retained.committed_at_micros))
        {
            return Err(checkpoint_rollback());
        }
        let evidence_id = field(&receipt, "journal_security_evidence_id");
        let evidence = read(crate::JOURNAL_SECURITY_EVIDENCE.label, book, evidence_id)?
            .ok_or_else(checkpoint_rollback)?;
        let journal = read(crate::JOURNAL_ENTRY.label, book, &retained.journal_id)?
            .ok_or_else(checkpoint_rollback)?;
        if evidence_id.is_empty()
            || evidence.get("restored").is_some()
            || field(&evidence, "id") != evidence_id
            || field(&evidence, "book_id") != scope.book_id
            || field(&evidence, "user_id") != scope.user_id
            || field(&evidence, "offline_confirmation_id") != retained.receipt_id
            || field(&evidence, "journal_id") != retained.journal_id
            || field(&evidence, "journal_hash") != retained.journal_hash
            || evidence["recorded_at_micros"].as_i64() != Some(retained.committed_at_micros)
            || field(&journal, "id") != retained.journal_id
            || field(&journal, "book_id") != scope.book_id
            || field(&journal, "entry_hash") != retained.journal_hash
        {
            return Err(checkpoint_rollback());
        }
        Ok(())
    }

    fn require_current_device(
        &self,
        scope: &BookScope,
        read: &mut impl FnMut(&str, Option<&str>, &str) -> Result<Option<Value>, StoreError>,
    ) -> Result<(), StoreError> {
        let row = read(
            self.device.kind().label,
            self.device.book_id(),
            self.device.id(),
        )?;
        crate::sync_device::require_current(scope, self.device.id(), &self.device, row)
    }

    pub(crate) fn receipt_id(&self, scope: &BookScope) -> String {
        receipt_id(scope, self.device.id(), &self.lease, self.sequence)
    }

    pub(crate) fn plan(
        &self,
        scope: &BookScope,
        journal: &Value,
        evidence: &Value,
        mut read: impl FnMut(&str, Option<&str>, &str) -> Result<Option<Value>, StoreError>,
    ) -> Result<(Value, Value), StoreError> {
        self.require_current_device(scope, &mut read)?;
        self.require_retained_confirmation(scope, &mut read)?;
        let book = Some(scope.book_id.as_str());
        let head = head_id(scope, self.device.id(), &self.lease);
        if read(OFFLINE_CONFIRMATION.label, book, &self.receipt_id(scope))?.is_some() {
            return Err(StoreError::Conflict(
                "offline confirmation sequence has already been used".into(),
            ));
        }
        match read(OFFLINE_CONFIRMATION_HEAD.label, book, &head)? {
            None if self.sequence == 1 && self.previous.is_none() => {}
            Some(prior) => {
                let prior_sequence = prior["sequence"].as_u64().ok_or_else(evidence_changed)?;
                if prior.get("restored").is_some()
                    || !self.scope_matches(scope, &prior)
                    || prior_sequence.checked_add(1) != Some(self.sequence)
                    || Some(field(&prior, "submission_digest")) != self.previous.as_deref()
                {
                    return Err(conflict());
                }
                let id = receipt_id(scope, self.device.id(), &self.lease, prior_sequence);
                let previous =
                    read(OFFLINE_CONFIRMATION.label, book, &id)?.ok_or_else(evidence_changed)?;
                if field(&prior, "receipt_id") != id
                    || previous.get("restored").is_some()
                    || !self.scope_matches(scope, &previous)
                    || previous["sequence"].as_u64() != Some(prior_sequence)
                    || field(&previous, "submission_digest") != field(&prior, "submission_digest")
                    || field(&previous, "journal_id").is_empty()
                    || field(&previous, "journal_hash").is_empty()
                    || field(&previous, "journal_security_evidence_id").is_empty()
                {
                    return Err(evidence_changed());
                }
                let prior_entry = read(
                    crate::JOURNAL_ENTRY.label,
                    book,
                    field(&previous, "journal_id"),
                )?
                .ok_or_else(evidence_changed)?;
                let prior_evidence = read(
                    crate::JOURNAL_SECURITY_EVIDENCE.label,
                    book,
                    field(&previous, "journal_security_evidence_id"),
                )?
                .ok_or_else(evidence_changed)?;
                if field(&prior_entry, "entry_hash") != field(&previous, "journal_hash")
                    || field(&prior_evidence, "offline_confirmation_id") != id
                    || field(&prior_evidence, "journal_id") != field(&previous, "journal_id")
                    || field(&prior_evidence, "journal_hash") != field(&previous, "journal_hash")
                {
                    return Err(evidence_changed());
                }
            }
            None => return Err(conflict()),
        }
        let receipt_id = self.receipt_id(scope);
        let receipt = json!({
            "id": receipt_id, "book_id": scope.book_id, "user_id": scope.user_id,
            "device_id": self.device.id(), "lease_digest": self.lease,
            "sequence": self.sequence, "submission_digest": self.submission,
            "journal_id": field(journal, "id"), "journal_hash": field(journal, "entry_hash"),
            "journal_security_evidence_id": field(evidence, "id"),
            "committed_at_micros": evidence["recorded_at_micros"],
        });
        let next = json!({
            "id": head, "book_id": scope.book_id, "user_id": scope.user_id,
            "device_id": self.device.id(), "lease_digest": self.lease,
            "sequence": self.sequence, "submission_digest": self.submission, "receipt_id": receipt_id,
        });
        Ok((receipt, next))
    }

    fn scope_matches(&self, scope: &BookScope, row: &Value) -> bool {
        field(row, "book_id") == scope.book_id
            && field(row, "user_id") == scope.user_id
            && field(row, "device_id") == self.device.id()
            && field(row, "lease_digest") == self.lease
    }

    pub(crate) fn check_replay(
        &self,
        scope: &BookScope,
        evidence: &Value,
        mut read: impl FnMut(&str, Option<&str>, &str) -> Result<Option<Value>, StoreError>,
    ) -> Result<(), StoreError> {
        self.require_current_device(scope, &mut read)?;
        self.require_retained_confirmation(scope, &mut read)?;
        let id = self.receipt_id(scope);
        let receipt = read(OFFLINE_CONFIRMATION.label, Some(&scope.book_id), &id)?
            .ok_or_else(evidence_changed)?;
        if receipt.get("restored").is_some()
            || !self.scope_matches(scope, &receipt)
            || field(evidence, "offline_confirmation_id") != id
            || field(&receipt, "id") != id
            || receipt["sequence"].as_u64() != Some(self.sequence)
            || field(&receipt, "submission_digest") != self.submission
            || field(&receipt, "journal_id") != field(evidence, "journal_id")
            || field(&receipt, "journal_hash") != field(evidence, "journal_hash")
            || field(&receipt, "journal_security_evidence_id") != field(evidence, "id")
            || receipt
                .get("committed_at_micros")
                .is_some_and(|time| time.as_i64() != evidence["recorded_at_micros"].as_i64())
        {
            return Err(evidence_changed());
        }
        Ok(())
    }
}

pub fn head_id(scope: &BookScope, device: &str, lease: &str) -> String {
    sha256_hex(
        json!([
            "vimbai.offline-confirmation-head.v1",
            scope.book_id,
            scope.user_id,
            device,
            lease
        ])
        .to_string()
        .as_bytes(),
    )
}

pub fn receipt_id(scope: &BookScope, device: &str, lease: &str, sequence: u64) -> String {
    sha256_hex(
        json!([
            "vimbai.offline-confirmation.v1",
            head_id(scope, device, lease),
            sequence
        ])
        .to_string()
        .as_bytes(),
    )
}

fn digest(value: &str) -> bool {
    value.len() == 64
        && value
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
}

fn checkpoint_rollback() -> StoreError {
    StoreError::Conflict("security.sync.retained_confirmation_mismatch".into())
}

fn conflict() -> StoreError {
    StoreError::Conflict("offline journal does not follow the confirmed sequence".into())
}

pub(crate) fn reject_mutation(kind: RecordKind) -> Result<(), StoreError> {
    if [OFFLINE_CONFIRMATION, OFFLINE_CONFIRMATION_HEAD].contains(&kind) {
        return Err(StoreError::Forbidden(
            "offline confirmation requires the protected journal commit".into(),
        ));
    }
    Ok(())
}
