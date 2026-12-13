//! Persist a verified authoritative receipt beside its provisional replica record.

use serde_json::{json, Value};
use vimbai_common::hash::sha256_hex;

use crate::{
    journal_admission::JournalRecordFence, read::field, BookScope, RecordKind, StoreError,
    OFFLINE_REPLICA_RECEIPT,
};

pub struct ReceiptApplication<'a> {
    pub pending_id: &'a str,
    pub lease_digest: &'a str,
    pub sequence: u64,
    pub submission_digest: &'a str,
    pub authority_receipt_id: &'a str,
    pub journal_id: &'a str,
    pub journal_hash: &'a str,
    pub sealed_digest: &'a str,
    pub payload_digest: &'a str,
    pub clock_lower_bound: u64,
    pub signed_receipt: &'a str,
    pub device: &'a JournalRecordFence,
}

pub struct AppliedReceipt {
    pub id: String,
    pub replayed: bool,
}

pub(crate) struct ReceiptWrite {
    pub(crate) new_records: Option<(Value, Value)>,
    pub(crate) result: AppliedReceipt,
}

impl ReceiptApplication<'_> {
    pub(crate) fn require_device(
        &self,
        scope: &BookScope,
        read: impl FnOnce(&str, Option<&str>, &str) -> Result<Option<Value>, StoreError>,
    ) -> Result<(), StoreError> {
        let row = read(
            self.device.kind().label,
            self.device.book_id(),
            self.device.id(),
        )?;
        crate::sync_device::require_current(scope, self.device.id(), self.device, row)
    }

    pub(crate) fn clock_id(&self, scope: &BookScope) -> String {
        crate::offline_journal::clock_id(scope, self.device.id())
    }

    pub(crate) fn advance_clock(
        &self,
        scope: &BookScope,
        mut clock: Value,
    ) -> Result<Value, StoreError> {
        if field(&clock, "id") != self.clock_id(scope)
            || field(&clock, "book_id") != scope.book_id
            || field(&clock, "user_id") != scope.user_id
            || field(&clock, "device_id") != self.device.id()
            || clock.get("restored").is_some()
            || clock["lower_bound"]
                .as_u64()
                .is_none_or(|lower| self.clock_lower_bound < lower)
        {
            return Err(conflict());
        }
        clock["lower_bound"] = json!(self.clock_lower_bound);
        Ok(clock)
    }

    pub(crate) fn receipt_id(&self) -> String {
        sha256_hex(format!("vimbai.replica-applied-receipt.v1.{}", self.pending_id).as_bytes())
    }

    pub(crate) fn plan(
        &self,
        scope: &BookScope,
        mut pending: Value,
        prior: Option<Value>,
    ) -> Result<ReceiptWrite, StoreError> {
        let id = self.receipt_id();
        let scope_matches = |record: &Value| {
            field(record, "book_id") == scope.book_id
                && field(record, "user_id") == scope.user_id
                && field(record, "device_id") == self.device.id()
        };
        if !scope_matches(&pending)
            || pending.get("restored").is_some()
            || field(&pending, "id") != self.pending_id
            || field(&pending, "lease_digest") != self.lease_digest
            || pending["sequence"].as_u64() != Some(self.sequence)
            || field(&pending, "submission_digest") != self.submission_digest
            || field(&pending, "sealed_digest") != self.sealed_digest
            || sha256_hex(field(&pending, "sealed").as_bytes()) != self.sealed_digest
            || self.pending_id
                != crate::offline_journal::pending_id(
                    scope,
                    self.device.id(),
                    self.lease_digest,
                    self.sequence,
                )
            || self.authority_receipt_id
                != crate::offline_confirmation::receipt_id(
                    scope,
                    self.device.id(),
                    self.lease_digest,
                    self.sequence,
                )
        {
            return Err(conflict());
        }
        if let Some(prior) = prior {
            if !scope_matches(&prior)
                || prior.get("restored").is_some()
                || field(&pending, "status") != "confirmed"
                || field(&pending, "receipt_id") != id
                || field(&prior, "id") != id
                || field(&prior, "pending_id") != self.pending_id
                || field(&prior, "payload_digest") != self.payload_digest
                || field(&prior, "authority_receipt_id") != self.authority_receipt_id
                || field(&prior, "journal_id") != self.journal_id
                || field(&prior, "journal_hash") != self.journal_hash
                || field(&prior, "envelope_sha256")
                    != sha256_hex(field(&prior, "receipt").as_bytes())
            {
                return Err(conflict());
            }
            return Ok(ReceiptWrite {
                new_records: None,
                result: AppliedReceipt { id, replayed: true },
            });
        }
        if field(&pending, "status") != "provisional" || pending.get("receipt_id").is_some() {
            return Err(conflict());
        }
        pending["status"] = json!("confirmed");
        pending["receipt_id"] = json!(id);
        let receipt = json!({
            "id": id, "book_id": scope.book_id, "user_id": scope.user_id, "device_id": self.device.id(),
            "pending_id": self.pending_id, "authority_receipt_id": self.authority_receipt_id,
            "journal_id": self.journal_id, "journal_hash": self.journal_hash, "payload_digest": self.payload_digest,
            "receipt": self.signed_receipt, "envelope_sha256": sha256_hex(self.signed_receipt.as_bytes()),
        });
        Ok(ReceiptWrite {
            new_records: Some((pending, receipt)),
            result: AppliedReceipt {
                id,
                replayed: false,
            },
        })
    }
}

fn conflict() -> StoreError {
    StoreError::Conflict(
        "offline receipt does not match the retained provisional submission".into(),
    )
}

pub(crate) fn reject_mutation(kind: RecordKind) -> Result<(), StoreError> {
    if kind == OFFLINE_REPLICA_RECEIPT {
        return Err(StoreError::Forbidden(
            "replica receipts require verified application".into(),
        ));
    }
    Ok(())
}
