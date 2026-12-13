//! Write a protected invitation, its wrapped key and its receipt as one Book operation.

use serde_json::{json, Value};

use crate::{
    journal_admission::JournalRecordFence,
    journal_security::{evidence_changed, JournalSecurityGuard},
    read::field,
    BookScope, RecordKind, StoreError,
};

pub const MEMBERSHIP: RecordKind = RecordKind::new("SyncMembership", "OWNS_SYNC_MEMBERSHIP");
pub const METADATA: RecordKind = RecordKind::new("SyncMetadata", "OWNS_SYNC_METADATA");
pub const AUDIT: RecordKind = RecordKind::new("SyncAudit", "OWNS_SYNC_AUDIT");

pub fn canonical_invitation(payload: &Value) -> Vec<u8> {
    let mut command = json!(["vimbai.book-share.v1", payload]);
    command.sort_all_objects();
    command.to_string().into_bytes()
}

pub struct Invitation<'a> {
    pub payload: &'a Value,
    pub security: &'a JournalSecurityGuard,
    pub recipient: &'a JournalRecordFence,
    pub organisation_membership: Option<&'a JournalRecordFence>,
}

pub(crate) struct InvitationEffect {
    pub(crate) member: Option<Value>,
    pub(crate) key: Value,
    pub(crate) receipt: Value,
    pub(crate) answer: Value,
}

impl Invitation<'_> {
    pub(crate) fn actor(&self) -> &str {
        field(self.payload, "user_id")
    }

    pub(crate) fn metadata_key(&self) -> String {
        format!("_wrapped_key:{}", self.actor())
    }

    pub(crate) fn require_command(&self, scope: &BookScope) -> Result<(), StoreError> {
        self.security
            .require_disclosure(scope, &canonical_invitation(self.payload))?;
        if self.security.admission().is_none()
            || self.actor().is_empty()
            || self.actor() == scope.user_id
            || self.recipient.kind() != RecordKind::new("Account", "OWNS_ACCOUNT")
            || self.recipient.id() != self.actor()
            || field(self.payload, "role").is_empty()
            || field(self.payload, "role") == "owner"
            || field(self.payload, "wrapped_book_key").is_empty()
        {
            return Err(evidence_changed());
        }
        Ok(())
    }

    pub(crate) fn replay(&self, scope: &BookScope, receipt: &Value) -> Result<Value, StoreError> {
        self.security.require_operation_replay(scope, receipt)?;
        if field(receipt, "action") != "member.invited"
            || field(receipt, "recipient") != self.actor()
        {
            return Err(evidence_changed());
        }
        self.security.checked_now()?;
        Ok(json!({
            "service": "book-sync-service", "status": receipt["invitation_status"],
            "role": receipt["invitation_role"],
        }))
    }

    pub(crate) fn effect(
        &self,
        scope: &BookScope,
        current: Option<&Value>,
        key: Option<&Value>,
    ) -> Result<InvitationEffect, StoreError> {
        let role = field(self.payload, "role");
        let status = current.map_or("invited", |row| field(row, "status"));
        if !matches!(status, "active" | "invited")
            || (status == "active" && current.is_some_and(|row| field(row, "role") != role))
        {
            return Err(StoreError::Conflict(
                "protected invitation cannot change an active role or reinstate a removed member"
                    .into(),
            ));
        }
        let mut receipt = self.security.operation_evidence()?;
        let recorded_at = self.security.checked_now()?.div_euclid(1_000_000);
        let member =
            (status == "invited").then(|| {
                let mut row = current.cloned().unwrap_or_else(|| json!({
                "id": vimbai_common::ids::service_id(), "book_id": scope.book_id,
                "member_user_id": self.actor(), "status": "invited", "created_at": recorded_at,
            }));
                row["role"] = json!(role);
                row["display_name"] = json!(field(self.payload, "display_name"));
                row["invited_by"] = json!(scope.user_id);
                row
            });
        let mut key = key.cloned().unwrap_or_else(|| json!({
            "id": vimbai_common::ids::service_id(), "book_id": scope.book_id, "key": self.metadata_key(),
        }));
        key["value"] = self.payload["wrapped_book_key"].clone();
        key["updated_at"] = json!(recorded_at);
        key["updated_by"] = json!(scope.user_id);

        receipt["action"] = json!("member.invited");
        receipt["actor"] = json!(scope.user_id);
        receipt["recipient"] = json!(self.actor());
        receipt["detail"] = json!(format!("{}:{role}", self.actor()));
        receipt["created_at"] = json!(recorded_at);
        receipt["invitation_status"] = json!(status);
        receipt["invitation_role"] = json!(role);
        let answer = self.replay(scope, &receipt)?;
        Ok(InvitationEffect {
            member,
            key,
            receipt,
            answer,
        })
    }
}
