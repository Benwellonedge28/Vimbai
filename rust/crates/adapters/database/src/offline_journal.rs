//! Atomically stage encrypted provisional commands and their resumable checkpoints.

use serde_json::{json, Value};
use vimbai_common::hash::sha256_hex;

use crate::{
    read::{field, refused},
    BookScope, RecordKind, StoreError, OFFLINE_JOURNAL_CLOCK, OFFLINE_JOURNAL_HEAD,
    OFFLINE_JOURNAL_PENDING,
};

pub struct OfflineStage<'a> {
    pub lease: &'a str,
    pub device: &'a str,
    pub sequence: u64,
    pub submission: &'a str,
    pub expected_head: Option<(u64, &'a str)>,
    pub clock_lower_bound: u64,
    pub device_fence: Option<&'a crate::journal_admission::JournalRecordFence>,
    pub sealed_record: &'a str,
}

pub fn head_id(scope: &BookScope, device: &str, lease: &str) -> String {
    let key = json!([
        "vimbai.offline-head.v1",
        scope.book_id,
        scope.user_id,
        device,
        lease
    ]);
    sha256_hex(key.to_string().as_bytes())
}

pub(crate) fn clock_id(scope: &BookScope, device: &str) -> String {
    let key = json!([
        "vimbai.offline-clock.v1",
        scope.book_id,
        scope.user_id,
        device
    ]);
    sha256_hex(key.to_string().as_bytes())
}

pub fn pending_id(scope: &BookScope, device: &str, lease: &str, sequence: u64) -> String {
    let key = json!([
        "vimbai.offline-pending.v1",
        head_id(scope, device, lease),
        sequence
    ]);
    sha256_hex(key.to_string().as_bytes())
}

#[derive(Debug, Eq, PartialEq)]
pub struct OfflineStageReceipt {
    pub id: String,
    pub sequence: u64,
    pub replayed: bool,
}

pub(crate) struct OfflineWrite {
    pub(crate) pending: Option<Value>,
    pub(crate) head: Value,
    pub(crate) clock: Value,
    pub(crate) receipt: OfflineStageReceipt,
}

/// Select one deliverable for an authenticated replica stream.
pub struct OfflineOutbox<'a> {
    pub device: &'a str,
    pub lease_digest: Option<&'a str>,
    pub clock_lower_bound: u64,
    pub device_fence: &'a crate::journal_admission::JournalRecordFence,
}

impl OfflineOutbox<'_> {
    pub fn command(&self) -> Vec<u8> {
        json!([
            "vimbai.offline-outbox.v1",
            self.device,
            self.lease_digest,
            self.clock_lower_bound
        ])
        .to_string()
        .into_bytes()
    }

    pub(crate) fn require_clock(
        &self,
        scope: &BookScope,
        read: impl FnOnce(&str, Option<&str>, &str) -> Result<Option<Value>, StoreError>,
    ) -> Result<(), StoreError> {
        let id = clock_id(scope, self.device);
        let clock =
            read(OFFLINE_JOURNAL_CLOCK.label, Some(&scope.book_id), &id)?.ok_or_else(|| {
                StoreError::Conflict("offline outbox clock checkpoint is missing".into())
            })?;
        if clock.get("restored").is_some()
            || field(&clock, "id") != id
            || field(&clock, "book_id") != scope.book_id
            || field(&clock, "user_id") != scope.user_id
            || field(&clock, "device_id") != self.device
            || clock["lower_bound"]
                .as_u64()
                .is_none_or(|lower| self.clock_lower_bound < lower)
        {
            return Err(StoreError::Conflict(
                "offline outbox clock checkpoint failed validation".into(),
            ));
        }
        Ok(())
    }

    pub(crate) fn require_device(
        &self,
        scope: &BookScope,
        read: impl FnOnce(&str, Option<&str>, &str) -> Result<Option<Value>, StoreError>,
    ) -> Result<(), StoreError> {
        require_device_fence(scope, self.device, self.device_fence, read)
    }
}

fn require_device_fence(
    scope: &BookScope,
    device: &str,
    fence: &crate::journal_admission::JournalRecordFence,
    read: impl FnOnce(&str, Option<&str>, &str) -> Result<Option<Value>, StoreError>,
) -> Result<(), StoreError> {
    let row = read(fence.kind().label, fence.book_id(), fence.id())?;
    crate::sync_device::require_current(scope, device, fence, row)
}

impl OfflineStage<'_> {
    pub(crate) fn require_registered_device(
        &self,
        scope: &BookScope,
        read: impl FnOnce(&str, Option<&str>, &str) -> Result<Option<Value>, StoreError>,
    ) -> Result<(), StoreError> {
        if let Some(fence) = self.device_fence {
            require_device_fence(scope, self.device, fence, read)?;
        }
        Ok(())
    }

    pub(crate) fn head_id(&self, scope: &BookScope) -> String {
        head_id(scope, self.device, self.lease)
    }

    pub(crate) fn clock_id(&self, scope: &BookScope) -> String {
        clock_id(scope, self.device)
    }

    pub(crate) fn pending_id(&self, scope: &BookScope) -> String {
        self.pending_id_for(scope, self.sequence)
    }

    pub(crate) fn pending_id_for(&self, scope: &BookScope, sequence: u64) -> String {
        pending_id(scope, self.device, self.lease, sequence)
    }

    pub(crate) fn plan(
        &self,
        scope: &BookScope,
        held: Option<Value>,
        clock: Option<Value>,
        pending: Option<Value>,
        retained_submission: Option<Value>,
    ) -> Result<OfflineWrite, StoreError> {
        let conflict = || {
            StoreError::Conflict("offline submission diverges from the retained checkpoint".into())
        };
        if self.device.is_empty()
            || self.sequence == 0
            || self.sealed_record.is_empty()
            || ![self.lease, self.submission].iter().all(|digest| {
                digest.len() == 64
                    && digest
                        .bytes()
                        .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
            })
        {
            return Err(refused("invalid protected offline staging input"));
        }
        for record in held
            .iter()
            .chain(clock.iter())
            .chain(pending.iter())
            .chain(retained_submission.iter())
        {
            if field(record, "book_id") != scope.book_id
                || field(record, "user_id") != scope.user_id
                || field(record, "device_id") != self.device
                || record.get("restored").is_some()
            {
                return Err(conflict());
            }
        }
        if held.is_some() && clock.is_none() {
            return Err(conflict());
        }
        if let Some(clock) = &clock {
            if clock["lower_bound"]
                .as_u64()
                .is_none_or(|prior| self.clock_lower_bound < prior)
            {
                return Err(conflict());
            }
        }
        let head_id = self.head_id(scope);
        let pending_id = self.pending_id(scope);
        let prior = held
            .as_ref()
            .map(|head| {
                if field(head, "lease_digest") != self.lease {
                    return Err(conflict());
                }
                let seq = head["sequence"]
                    .as_u64()
                    .filter(|seq| *seq > 0)
                    .ok_or_else(conflict)?;
                Ok((seq, field(head, "submission_digest")))
            })
            .transpose()?;

        if let Some((sequence, digest)) = prior {
            let retained_submission = retained_submission.ok_or_else(conflict)?;
            let sealed = field(&retained_submission, "sealed");
            if field(&retained_submission, "lease_digest") != self.lease
                || retained_submission["sequence"].as_u64() != Some(sequence)
                || field(&retained_submission, "submission_digest") != digest
                || sealed.is_empty()
                || field(&retained_submission, "sealed_digest") != sha256_hex(sealed.as_bytes())
            {
                return Err(conflict());
            }
        }
        let replayed = prior == Some((self.sequence, self.submission));
        let pending = if replayed {
            None
        } else {
            let next = prior.map_or(Some(1), |(sequence, _)| sequence.checked_add(1));
            if prior != self.expected_head || next != Some(self.sequence) || pending.is_some() {
                return Err(conflict());
            }
            Some(json!({
                "id": pending_id, "book_id": scope.book_id, "user_id": scope.user_id,
                "device_id": self.device, "lease_digest": self.lease, "sequence": self.sequence,
                "submission_digest": self.submission, "status": "provisional",
                "sealed": self.sealed_record, "sealed_digest": sha256_hex(self.sealed_record.as_bytes()),
            }))
        };
        Ok(OfflineWrite {
            pending,
            head: json!({
                "id": head_id, "book_id": scope.book_id, "user_id": scope.user_id,
                "device_id": self.device, "lease_digest": self.lease, "sequence": self.sequence,
                "submission_digest": self.submission,
            }),
            clock: json!({
                "id": self.clock_id(scope), "book_id": scope.book_id, "user_id": scope.user_id,
                "device_id": self.device, "lower_bound": self.clock_lower_bound,
            }),
            receipt: OfflineStageReceipt {
                id: pending_id,
                sequence: self.sequence,
                replayed,
            },
        })
    }
}

pub(crate) fn reject_mutation(kind: RecordKind) -> Result<(), StoreError> {
    if [
        OFFLINE_JOURNAL_HEAD,
        OFFLINE_JOURNAL_CLOCK,
        OFFLINE_JOURNAL_PENDING,
    ]
    .contains(&kind)
    {
        return Err(StoreError::Forbidden(
            "offline records require the protected staging path".into(),
        ));
    }
    Ok(())
}
