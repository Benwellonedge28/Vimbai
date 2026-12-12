//! Preconditions shared by providers committing a protected journal.

use serde_json::{json, Value};
use vimbai_common::{clock::unix_microseconds, hash::sha256_hex};

use crate::{
    delegation_usage::DelegationUse, journal_admission::JournalAdmissionFence,
    journal_reversal::JournalReversalTarget, offline_confirmation::OfflineConfirmation,
    read::field, BookScope, StoreError,
};

/// An application-issued precondition. The adapter verifies it inside the write transaction.
pub struct JournalSecurityGuard {
    book_id: String,
    actor_id: String,
    authority_revision: String,
    envelope_sha256: String,
    command_sha256: String,
    checked_at_micros: i64,
    expires_at_micros: i64,
    evidence_id: String,
    operation_key_sha256: String,
    approval: Option<JournalApprovalGuard>,
    warning_acknowledgement_digest: Option<String>,
    delegation: Option<DelegationUse>,
    offline_confirmation: Option<OfflineConfirmation>,
    reversal: Option<JournalReversalTarget>,
    admission: Option<JournalAdmissionFence>,
}

impl JournalSecurityGuard {
    /// Only used by the trusted security layer after evaluating a canonical command.
    pub fn from_authorised_command(
        scope: &BookScope,
        authority_revision: &str,
        envelope_sha256: &str,
        command_sha256: &str,
        checked_at_micros: i64,
        expires_at_micros: i64,
        idempotency_key: &str,
    ) -> Result<Self, StoreError> {
        if idempotency_key.trim().is_empty()
            || idempotency_key.chars().any(char::is_control)
            || expires_at_micros <= checked_at_micros
            || ![authority_revision, envelope_sha256, command_sha256]
                .iter()
                .all(|digest| {
                    digest.len() == 64
                        && digest
                            .bytes()
                            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
                })
        {
            return Err(StoreError::Invalid(
                "invalid journal security precondition".into(),
            ));
        }
        let address = json!(["vimbai.journal-security.v1", scope.book_id, idempotency_key]);
        Ok(Self {
            book_id: scope.book_id.clone(),
            actor_id: scope.user_id.clone(),
            authority_revision: authority_revision.to_owned(),
            envelope_sha256: envelope_sha256.to_owned(),
            command_sha256: command_sha256.to_owned(),
            checked_at_micros,
            expires_at_micros,
            evidence_id: sha256_hex(address.to_string().as_bytes()),
            operation_key_sha256: sha256_hex(idempotency_key.as_bytes()),
            approval: None,
            warning_acknowledgement_digest: None,
            delegation: None,
            offline_confirmation: None,
            reversal: None,
            admission: None,
        })
    }

    /// Carry an acknowledgement validated by the trusted manual journal security boundary.
    pub fn with_acknowledged_warning(
        mut self,
        scope: &BookScope,
        canonical_command: &[u8],
        commitment: &str,
    ) -> Result<Self, StoreError> {
        self.require_command(scope, canonical_command)?;
        if commitment.len() != 64
            || !commitment
                .bytes()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
            || self.warning_acknowledgement_digest.is_some()
        {
            return Err(StoreError::Invalid(
                "invalid protected journal warning commitment".into(),
            ));
        }
        self.warning_acknowledgement_digest = Some(commitment.to_owned());
        Ok(self)
    }

    pub fn with_admission(
        mut self,
        scope: &BookScope,
        admission: &JournalAdmissionFence,
    ) -> Result<Self, StoreError> {
        self.require_scope(scope)?;
        admission.require_scope(scope)?;
        self.admission = Some(admission.clone());
        Ok(self)
    }

    pub fn with_reversal(
        mut self,
        scope: &BookScope,
        target: JournalReversalTarget,
        posting: &Value,
    ) -> Result<Self, StoreError> {
        if self.delegation.is_some() {
            return Err(StoreError::Forbidden(
                "delegation is scoped to manual journal posting".into(),
            ));
        }
        self.require_command(scope, &target.canonical(posting)?)?;
        self.reversal = Some(target);
        Ok(self)
    }

    pub(crate) fn require_journal_effect(&self, entry: &Value) -> Result<(), StoreError> {
        let expected = self
            .reversal
            .as_ref()
            .map_or("", JournalReversalTarget::entry_id);
        if field(entry, "reverses_entry_id") != expected {
            return Err(StoreError::Forbidden(
                "journal reversal target differs from authorisation".into(),
            ));
        }
        Ok(())
    }

    pub(crate) fn require_reversal_original(&self, original: &Value) -> Result<(), StoreError> {
        if let Some(target) = &self.reversal {
            if field(original, "id") != target.entry_id()
                || field(original, "entry_hash") != target.expected_hash()
            {
                return Err(StoreError::Conflict(
                    "original journal changed after reversal authorisation".into(),
                ));
            }
        }
        Ok(())
    }

    pub fn with_workflow_approval(
        mut self,
        approval: JournalApprovalGuard,
    ) -> Result<Self, StoreError> {
        if self.delegation.is_some()
            || self.offline_confirmation.is_some()
            || approval.book_id != self.book_id
            || approval.maker_id != self.actor_id
            || approval.authority_revision != self.authority_revision
            || approval.command_sha256 != self.command_sha256
            || approval.operation_key_sha256 != self.operation_key_sha256
        {
            return Err(StoreError::Forbidden(
                "approval does not match the journal operation".into(),
            ));
        }
        self.expires_at_micros = self.expires_at_micros.min(approval.deadline);
        self.checked_now()?;
        self.approval = Some(approval);
        Ok(self)
    }

    pub fn with_delegation(
        mut self,
        scope: &BookScope,
        delegation: DelegationUse,
    ) -> Result<Self, StoreError> {
        self.require_scope(scope)?;
        delegation.require_binding(scope, &self.authority_revision, &self.command_sha256)?;
        if self.admission.is_none()
            || self.offline_confirmation.is_some()
            || self.approval.is_some()
            || self.reversal.is_some()
            || self.delegation.is_some()
        {
            return Err(StoreError::Forbidden(
                "delegation requires a live protected manual journal decision".into(),
            ));
        }
        self.evidence_id = sha256_hex(
            format!("vimbai.delegated-journal-effect.v1.{}", self.evidence_id).as_bytes(),
        );
        self.delegation = Some(delegation);
        Ok(self)
    }

    pub(crate) fn delegation(&self) -> Option<&DelegationUse> {
        self.delegation.as_ref()
    }

    pub(crate) fn check_delegation_replay(
        &self,
        evidence: &Value,
        mut read: impl FnMut(crate::RecordKind, &str) -> Result<Option<Value>, StoreError>,
    ) -> Result<(), StoreError> {
        match &self.delegation {
            Some(delegation) => {
                delegation.require_issued(self.checked_now()?, &mut read)?;
                let receipt = read(crate::DELEGATION_USE_RECEIPT, &delegation.receipt_id())?
                    .ok_or_else(evidence_changed)?;
                delegation.verify_replay(evidence, &receipt)
            }
            None if evidence.get("delegation_use_id").is_some() => Err(evidence_changed()),
            None => Ok(()),
        }
    }

    pub fn with_offline_confirmation(
        mut self,
        scope: &BookScope,
        confirmation: OfflineConfirmation,
    ) -> Result<Self, StoreError> {
        self.require_scope(scope)?;
        if self.admission.is_none()
            || self.reversal.is_some()
            || self.approval.is_some()
            || self.delegation.is_some()
        {
            return Err(StoreError::Forbidden(
                "offline confirmation requires a live manual posting admission".into(),
            ));
        }
        let id = confirmation.receipt_id(scope);
        self.evidence_id = sha256_hex(format!("vimbai.offline-journal-effect.v1.{id}").as_bytes());
        self.offline_confirmation = Some(confirmation);
        Ok(self)
    }

    pub(crate) fn offline_confirmation(&self) -> Option<&OfflineConfirmation> {
        self.offline_confirmation.as_ref()
    }

    pub(crate) fn check_offline_replay(
        &self,
        scope: &BookScope,
        evidence: &Value,
        read: impl FnMut(&str, Option<&str>, &str) -> Result<Option<Value>, StoreError>,
    ) -> Result<(), StoreError> {
        match &self.offline_confirmation {
            Some(confirmation) => confirmation.check_replay(scope, evidence, read),
            None if evidence.get("offline_confirmation_id").is_some() => Err(evidence_changed()),
            None => Ok(()),
        }
    }

    pub(crate) fn hosted_approval(&self) -> Option<&JournalApprovalGuard> {
        self.admission.as_ref()?;
        self.approval.as_ref()
    }

    pub(crate) fn approval_consumption(&self, journal: &Value) -> Option<Value> {
        self.approval.as_ref().map(|approval| {
            json!({
                "id": approval.consumption_id,
                "book_id": approval.book_id,
                "user_id": approval.maker_id,
                "journal_id": field(journal, "id"),
                "security_evidence_id": self.evidence_id,
                "authority_revision": approval.authority_revision,
                "command_sha256": approval.command_sha256,
                "envelope": approval.envelope,
            })
        })
    }

    pub fn before_unix_seconds(mut self, expires_at: u64) -> Result<Self, StoreError> {
        let micros = i64::try_from(expires_at)
            .ok()
            .and_then(|value| value.checked_mul(1_000_000))
            .ok_or_else(|| StoreError::Invalid("invalid protected workflow deadline".into()))?;
        self.expires_at_micros = self.expires_at_micros.min(micros);
        self.checked_now()?;
        Ok(self)
    }

    pub(crate) fn admission(&self) -> Option<&JournalAdmissionFence> {
        self.admission.as_ref()
    }

    pub(crate) fn require_disclosure(
        &self,
        scope: &BookScope,
        canonical: &[u8],
    ) -> Result<(), StoreError> {
        if self.admission().is_none() {
            return Err(StoreError::Forbidden(
                "protected disclosure requires durable admission".into(),
            ));
        }
        self.require_command(scope, canonical)
    }

    pub fn require_command(&self, scope: &BookScope, canonical: &[u8]) -> Result<(), StoreError> {
        self.require_scope(scope)?;
        if sha256_hex(canonical) != self.command_sha256 {
            return Err(StoreError::Forbidden(
                "journal command changed after authorisation".into(),
            ));
        }
        Ok(())
    }

    pub fn require_workflow_binding(
        &self,
        scope: &BookScope,
        authority_revision: &str,
        command_sha256: &str,
        operation_key_sha256: &str,
    ) -> Result<(), StoreError> {
        self.require_scope(scope)?;
        if authority_revision != self.authority_revision
            || command_sha256 != self.command_sha256
            || operation_key_sha256 != self.operation_key_sha256
        {
            return Err(StoreError::Forbidden(
                "journal review changed after authorisation".into(),
            ));
        }
        Ok(())
    }

    fn require_scope(&self, scope: &BookScope) -> Result<(), StoreError> {
        if self.book_id != scope.book_id || self.actor_id != scope.user_id {
            return Err(StoreError::Forbidden(
                "journal authorisation is outside the requested scope".into(),
            ));
        }
        Ok(())
    }

    pub(crate) fn require_authority(
        &self,
        scope: &BookScope,
        record: &Value,
    ) -> Result<(), StoreError> {
        self.require_scope(scope)?;
        self.checked_now()?;
        if record
            .get("suspended")
            .is_some_and(|flag| flag.as_bool() != Some(false))
        {
            return Err(StoreError::Forbidden(
                "security.policy.authority_suspended".into(),
            ));
        }
        if field(record, "revision") != self.authority_revision
            || sha256_hex(field(record, "envelope").as_bytes()) != self.envelope_sha256
        {
            return Err(authority_changed());
        }
        Ok(())
    }

    pub(crate) fn evidence_id(&self) -> &str {
        &self.evidence_id
    }

    pub(crate) fn require_operation_replay(
        &self,
        scope: &BookScope,
        evidence: &Value,
    ) -> Result<(), StoreError> {
        self.require_scope(scope)?;
        if field(evidence, "id") != self.evidence_id
            || field(evidence, "book_id") != self.book_id
            || field(evidence, "user_id") != self.actor_id
        {
            return Err(StoreError::Forbidden(
                "journal operation belongs to a different scope".into(),
            ));
        }
        if field(evidence, "command_sha256") != self.command_sha256 {
            return Err(StoreError::Invalid(
                "journal operation key was used for different input".into(),
            ));
        }
        Ok(())
    }

    pub(crate) fn require_replay<'a>(
        &self,
        scope: &BookScope,
        evidence: &'a Value,
    ) -> Result<&'a str, StoreError> {
        self.require_operation_replay(scope, evidence)?;
        match (
            &self.warning_acknowledgement_digest,
            evidence.get("warning_acknowledgement_sha256"),
        ) {
            (Some(expected), Some(stored)) if stored.as_str() == Some(expected.as_str()) => {}
            (None, None) => {}
            _ => return Err(evidence_changed()),
        }
        let journal = field(evidence, "journal_id");
        if journal.is_empty() {
            return Err(evidence_changed());
        }
        Ok(journal)
    }

    pub(crate) fn verify_replayed_journal(
        &self,
        evidence: &Value,
        journal: &Value,
        lines: &[Value],
    ) -> Result<(), StoreError> {
        let id = field(journal, "id");
        let hash = field(journal, "entry_hash");
        if id != field(evidence, "journal_id")
            || field(journal, "book_id") != self.book_id
            || hash.is_empty()
            || hash != field(evidence, "journal_hash")
            || lines
                .iter()
                .any(|line| field(line, "book_id") != self.book_id || field(line, "entry_id") != id)
        {
            return Err(evidence_changed());
        }
        self.require_journal_effect(journal)?;
        if let Some(target) = &self.reversal {
            if field(evidence, "reverses_entry_hash") != target.expected_hash()
                || field(evidence, "reverses_entry_id") != target.entry_id()
            {
                return Err(evidence_changed());
            }
        }
        self.checked_now()?;
        Ok(())
    }

    pub(crate) fn operation_evidence(&self) -> Result<Value, StoreError> {
        Ok(json!({
            "id": self.evidence_id,
            "book_id": self.book_id,
            "user_id": self.actor_id,
            "command_sha256": self.command_sha256,
            "authority_revision": self.authority_revision,
            "authority_envelope_sha256": self.envelope_sha256,
            "evaluated_at_micros": self.checked_at_micros,
            "recorded_at_micros": self.checked_now()?,
        }))
    }

    pub(crate) fn evidence(&self, journal: &Value) -> Result<Value, StoreError> {
        let mut evidence = self.operation_evidence()?;
        evidence["journal_id"] = json!(field(journal, "id"));
        evidence["journal_hash"] = json!(field(journal, "entry_hash"));
        if let Some(warning) = &self.warning_acknowledgement_digest {
            evidence["warning_acknowledgement_sha256"] = json!(warning);
        }
        if let Some(delegation) = &self.delegation {
            evidence["delegation_use_id"] = json!(delegation.receipt_id());
        }
        if let Some(confirmation) = &self.offline_confirmation {
            let scope = BookScope::new(self.actor_id.as_str(), self.book_id.as_str());
            evidence["offline_confirmation_id"] = json!(confirmation.receipt_id(&scope));
        }
        if let Some(target) = &self.reversal {
            evidence["reverses_entry_id"] = json!(target.entry_id());
            evidence["reverses_entry_hash"] = json!(target.expected_hash());
        }
        if let Some(approval) = &self.approval {
            evidence["approval_consumption_id"] = json!(approval.consumption_id);
            evidence["approval_envelope_sha256"] = json!(sha256_hex(approval.envelope.as_bytes()));
        }
        Ok(evidence)
    }

    // The clock can advance or move backwards between authorisation and commit.
    pub(crate) fn checked_now(&self) -> Result<i64, StoreError> {
        let now = unix_microseconds()
            .ok_or_else(|| StoreError::Graph("journal security clock unavailable".into()))?;
        if now < self.checked_at_micros || now >= self.expires_at_micros {
            return Err(StoreError::Conflict(
                "journal security authorisation is no longer current".into(),
            ));
        }
        Ok(now)
    }
}

/// Non-serialisable precondition made after the security authority verifies a workflow receipt.
pub struct JournalApprovalGuard {
    pub(crate) book_id: String,
    pub(crate) maker_id: String,
    pub(crate) authority_revision: String,
    pub(crate) command_sha256: String,
    pub(crate) operation_key_sha256: String,
    consumption_id: String,
    pub(crate) review_id: String,
    pub(crate) reviewers: Vec<String>,
    pub(crate) approved_at: u64,
    pub(crate) expires_at: u64,
    deadline: i64,
    envelope: String,
}

/// Durable review facts verified in the signed workflow document.
pub struct VerifiedReview {
    pub id: String,
    pub reviewers: Vec<String>,
    pub approved_at: u64,
    pub expires_at: u64,
}

impl JournalApprovalGuard {
    pub fn from_verified_workflow(
        scope: &BookScope,
        authority_revision: String,
        command_sha256: String,
        operation_key_sha256: String,
        deadline: i64,
        envelope: String,
        review: VerifiedReview,
    ) -> Result<Self, StoreError> {
        if review.id.is_empty()
            || review.id.trim() != review.id
            || review.id.chars().any(char::is_control)
            || envelope.is_empty()
        {
            return Err(StoreError::Invalid("invalid approval identity".into()));
        }
        let address = json!([
            "vimbai.journal-approval-consumption.v1",
            scope.book_id,
            review.id
        ]);
        Ok(Self {
            book_id: scope.book_id.clone(),
            maker_id: scope.user_id.clone(),
            authority_revision,
            command_sha256,
            operation_key_sha256,
            deadline,
            envelope,
            review_id: review.id,
            reviewers: review.reviewers,
            approved_at: review.approved_at,
            expires_at: review.expires_at,
            consumption_id: sha256_hex(address.to_string().as_bytes()),
        })
    }
}

pub(crate) fn verify_approval_consumption(
    evidence: &Value,
    consumption: &Value,
) -> Result<(), StoreError> {
    for (source, target) in [
        ("approval_consumption_id", "id"),
        ("book_id", "book_id"),
        ("user_id", "user_id"),
        ("journal_id", "journal_id"),
        ("id", "security_evidence_id"),
        ("authority_revision", "authority_revision"),
        ("command_sha256", "command_sha256"),
    ] {
        let expected = field(evidence, source);
        if expected.is_empty() || expected != field(consumption, target) {
            return Err(evidence_changed());
        }
    }
    let envelope = field(consumption, "envelope");
    if envelope.is_empty()
        || sha256_hex(envelope.as_bytes()) != field(evidence, "approval_envelope_sha256")
    {
        return Err(evidence_changed());
    }
    Ok(())
}

pub(crate) fn approval_already_used() -> StoreError {
    StoreError::Conflict("journal approval was already consumed".into())
}

pub(crate) fn require_protected_path(
    scope: &BookScope,
    authority: Option<Value>,
    guard: Option<&JournalSecurityGuard>,
) -> Result<(), StoreError> {
    match (authority, guard) {
        (Some(authority), Some(guard)) => guard.require_authority(scope, &authority),
        (Some(_), None) => Err(StoreError::Forbidden(
            "Book requires protected journal authorisation".into(),
        )),
        (None, Some(_)) => Err(authority_changed()),
        (None, None) => Ok(()),
    }
}

pub fn protected_review_vote_id(review: &str, task: &str) -> String {
    let address = json!(["vimbai.workflow-journal-review.v1", review, task]);
    sha256_hex(address.to_string().as_bytes())
}

pub fn security_authority_head_id(book_id: &str) -> String {
    sha256_hex(format!("vimbai.security-authority.{book_id}").as_bytes())
}

pub(crate) fn authority_changed() -> StoreError {
    StoreError::Conflict("journal security authority changed".into())
}

pub(crate) fn evidence_already_used() -> StoreError {
    StoreError::Conflict("journal security operation was already committed".into())
}

pub(crate) fn evidence_changed() -> StoreError {
    StoreError::Conflict("protected journal evidence cannot be reconciled".into())
}

/// Keep guarded access limited to explicitly registered append-only workflow and challenge records.
pub(crate) fn require_protected_workflow_kind(kind: crate::RecordKind) -> Result<(), StoreError> {
    if [
        crate::PROTECTED_WORKFLOW_INSTANCE,
        crate::PROTECTED_WORKFLOW_VOTE,
        crate::DELEGATION_JOURNAL_CHALLENGE,
    ]
    .contains(&kind)
    {
        return Ok(());
    }
    Err(StoreError::Invalid(
        "invalid protected workflow record kind".into(),
    ))
}
