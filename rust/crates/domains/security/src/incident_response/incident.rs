//! Track an incident's evidence chain and refuse incomplete or stale advancement.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};
use serde_json::json;
use vimbai_common::{clock::unix_seconds, hash::sha256_hex};
use vimbai_store::{read::refused, StoreError};

use crate::foundation::validation::identifier;

use super::{
    containment, recovery_requirements, remediation, severity, triage, Category, Checkpoint,
    EvidencePolicy, Severity,
};

#[derive(Clone, Copy, Debug, Eq, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Phase {
    Open,
    Triaged,
    Contained,
    Remediated,
    Recovered,
    Closed,
}

/// Source event for deterministic reconstruction by a trusted incident store.
/// Preserve the signed document and the original trusted time of acceptance.
pub struct Event<'a> {
    pub accepted_at: u64,
    pub checkpoint: Checkpoint,
    pub signed_envelope: &'a str,
}

pub struct Incident {
    id: String,
    policy: String,
    digest: String,
    head: String,
    category: Category,
    severity: Severity,
    phase: Phase,
    last_observed_at: u64,
    evidence: BTreeMap<Checkpoint, String>,
    artifacts: BTreeSet<String>,
    notice: bool,
}

impl Incident {
    /// A trusted Book responder opens an incident for a canonical target.
    /// For a whole-Book incident the target must be absent.
    pub fn open(
        id: String,
        policy: &EvidencePolicy,
        category: Category,
        target: Option<&str>,
        material_financial_impact: bool,
        detected_at: u64,
    ) -> Result<Self, StoreError> {
        let invalid = |_| refused("security.incident.invalid_identity");
        identifier(&id).map_err(invalid)?;
        if category.whole_book() != target.is_none() {
            return Err(refused("security.incident.invalid_target_scope"));
        }
        if let Some(target) = target {
            identifier(target).map_err(invalid)?;
        }
        let severity = if material_financial_impact {
            Severity::Critical
        } else {
            severity::minimum(category)
        };
        let digest = sha256_hex(
            json!([
                "vimbai.incident.v1",
                &id,
                policy.digest(),
                category,
                target,
                severity,
                detected_at,
            ])
            .to_string()
            .as_bytes(),
        );
        Ok(Self {
            id,
            policy: policy.digest().into(),
            head: digest.clone(),
            digest,
            category,
            severity,
            phase: Phase::Open,
            last_observed_at: detected_at,
            evidence: BTreeMap::new(),
            artifacts: BTreeSet::new(),
            notice: false,
        })
    }

    pub fn id(&self) -> &str {
        &self.id
    }
    pub fn digest(&self) -> &str {
        &self.digest
    }
    pub fn head(&self) -> &str {
        &self.head
    }
    pub fn phase(&self) -> Phase {
        self.phase
    }
    pub fn severity(&self) -> Severity {
        self.severity
    }

    /// Keep this digest outside the event log to detect a missing or replaced suffix.
    pub fn require_head(&self, retained_head: &str) -> Result<(), StoreError> {
        if self.head != retained_head {
            return Err(StoreError::Conflict(
                "security.incident.evidence_head_mismatch".into(),
            ));
        }
        Ok(())
    }

    /// Accept evidence using the host clock, returning the accepted time for replay.
    /// The caller persists this time with the exact signed envelope.
    pub fn accept_live(
        &mut self,
        policy: &EvidencePolicy,
        checkpoint: Checkpoint,
        signed_envelope: &str,
    ) -> Result<u64, StoreError> {
        let accepted_at = unix_seconds().ok_or_else(|| {
            StoreError::Graph("security.incident.trusted_clock_unavailable".into())
        })?;
        self.accept(
            policy,
            Event {
                accepted_at,
                checkpoint,
                signed_envelope,
            },
        )?;
        Ok(accepted_at)
    }

    /// Return the digest of the artifact attested for an accepted checkpoint.
    pub fn artifact_digest(&self, checkpoint: Checkpoint) -> Option<&str> {
        self.evidence.get(&checkpoint).map(String::as_str)
    }

    /// Checkpoints still required to advance from the current phase.
    pub fn outstanding(&self) -> impl Iterator<Item = Checkpoint> + '_ {
        self.transition()
            .0
            .iter()
            .copied()
            .filter(|item| !self.evidence.contains_key(item))
    }

    /// Append one verified checkpoint. A refusal leaves the state unchanged.
    fn accept(&mut self, policy: &EvidencePolicy, event: Event<'_>) -> Result<(), StoreError> {
        if policy.digest() != self.policy || event.accepted_at < self.last_observed_at {
            return Err(refused("security.incident.stale_or_foreign_evidence"));
        }
        let checkpoint = event.checkpoint;
        let notice = matches!(
            checkpoint,
            Checkpoint::NoticeDispatched | Checkpoint::NoticeDecisionRecorded
        );
        let (required, next) = self.transition();
        if self.phase == Phase::Closed
            || (!notice && !required.contains(&checkpoint))
            || (notice
                && (self.phase == Phase::Open
                    || !policy.notice().permits(checkpoint, self.severity)
                    || self.notice))
            || (checkpoint == Checkpoint::ClosureReviewed && !self.notice)
            || self.evidence.contains_key(&checkpoint)
        {
            return Err(refused("security.incident.invalid_checkpoint_order"));
        }
        let verified = policy.verify(
            event.signed_envelope,
            &self.digest,
            &self.head,
            self.phase,
            event.accepted_at,
            checkpoint,
        )?;
        if self.artifacts.contains(&verified.artifact) {
            return Err(refused("security.incident.duplicate_evidence_artifact"));
        }
        self.artifacts.insert(verified.artifact.clone());
        self.evidence.insert(verified.checkpoint, verified.artifact);
        self.head = sha256_hex(
            json!([
                "vimbai.incident-evidence-head.v1",
                verified.revision,
                event.accepted_at,
            ])
            .to_string()
            .as_bytes(),
        );
        self.notice |= notice;
        self.last_observed_at = event.accepted_at;
        if required.iter().all(|item| self.evidence.contains_key(item)) {
            self.phase = next;
        }
        Ok(())
    }

    /// Verify a retained event sequence, starting from the incident as opened.
    pub fn replay<'a>(
        mut self,
        policy: &EvidencePolicy,
        events: impl IntoIterator<Item = Event<'a>>,
        retained_head: &str,
    ) -> Result<Self, StoreError> {
        for event in events {
            self.accept(policy, event)?;
        }
        self.require_head(retained_head)?;
        Ok(self)
    }

    fn transition(&self) -> (&'static [Checkpoint], Phase) {
        match self.phase {
            Phase::Open => (triage::REQUIRED, Phase::Triaged),
            Phase::Triaged => (containment::required(self.category), Phase::Contained),
            Phase::Contained => (remediation::required(self.category), Phase::Remediated),
            Phase::Remediated => (
                recovery_requirements::required(self.category),
                Phase::Recovered,
            ),
            Phase::Recovered => (&[Checkpoint::ClosureReviewed], Phase::Closed),
            Phase::Closed => (&[], Phase::Closed),
        }
    }
}
