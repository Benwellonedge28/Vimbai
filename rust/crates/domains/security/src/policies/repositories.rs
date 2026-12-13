//! Durable signed protection snapshots over the existing Book store.

use serde_json::{json, Value};
use vimbai_common::clock::{unix_microseconds, unix_seconds};
use vimbai_store::{
    journal_security::security_authority_head_id, read::field, Graph, Records, RevisionGuard,
    StoreError, SECURITY_AUTHORITY, SECURITY_AUTHORITY_REVISION,
};

use crate::{
    access_evidence::integrity::checkpoint_contract::{verify_checkpoint, CheckpointAnchor},
    concurrency_security::policy_epoch::PolicyEpoch,
    context::builder::SecurityContext,
    cryptographic_policy::assurance_levels::KeyUse,
    evaluation::EvaluationBudget,
    key_policy::{
        book_keys::BookKeys, organisation_keys::OrganisationKeys,
        provider_requirements::PublicationTrust, security_domains::KeyDomain,
    },
};

use super::{
    identifiers::RevisionId,
    lifecycle::{
        approval::{self, LifecycleApproval},
        rollback,
        suspension::{self, Transition},
    },
    registry::{decode, verify_previous, SnapshotBudget, StoredAuthority},
    simulation::{
        comparison,
        reports::ComparisonReport,
        scenarios::{Scenario, ScenarioBudget},
    },
    versioning::compatibility::{require_predecessor, revision_changed},
};

/// The trusted host supplies the publication key for this Book. This interface
/// never resolves trust anchors from the submitted document or from Book records.
pub struct AuthorityRepository<'a, G: Graph + ?Sized> {
    graph: &'a G,
    trust: PublicationTrust<'a>,
    book_id: &'a str,
    budget: SnapshotBudget,
}

impl<'a, G: Graph + ?Sized> AuthorityRepository<'a, G> {
    pub fn for_configured_book(
        graph: &'a G,
        book_id: &'a str,
        trusted_public_key: &'a [u8],
        budget: SnapshotBudget,
    ) -> Self {
        Self {
            graph,
            trust: PublicationTrust::SingleKey(trusted_public_key),
            book_id,
            budget,
        }
    }

    pub fn for_trusted_keys(graph: &'a G, keys: &'a BookKeys, budget: SnapshotBudget) -> Self {
        Self {
            graph,
            trust: PublicationTrust::Book(keys),
            book_id: keys.domain().book_id(),
            budget,
        }
    }

    pub fn for_organisation_keys(
        graph: &'a G,
        keys: &'a OrganisationKeys,
        domain: &KeyDomain,
        budget: SnapshotBudget,
    ) -> Result<Self, StoreError> {
        Ok(Self::for_trusted_keys(
            graph,
            keys.for_book(domain)?,
            budget,
        ))
    }

    /// Authoritative consumers pin the current revision from an independently
    /// trusted source. A missing, stale, corrupt, or expired record fails closed.
    pub fn load_pinned(
        &self,
        context: &SecurityContext,
        expected_revision: &str,
    ) -> Result<StoredAuthority, StoreError> {
        let now = self.checked_now(context)?;
        self.load_pinned_at(context, expected_revision, now)
    }

    fn load_pinned_at(
        &self,
        context: &SecurityContext,
        expected_revision: &str,
        now: u64,
    ) -> Result<StoredAuthority, StoreError> {
        let expected_revision = RevisionId::parse(expected_revision)?.as_str();
        let record =
            Records::new(self.graph, SECURITY_AUTHORITY).get(context.scope(), &self.head_id())?;
        if field(&record, "revision") != expected_revision {
            return Err(revision_changed());
        }
        let authority = decode(
            field(&record, "envelope"),
            self.trust,
            self.budget,
            now,
            KeyUse::VerifyPinned,
        )?;
        authority.require_scope(context)?;
        if authority.revision_digest() != expected_revision {
            return Err(revision_changed());
        }
        suspension::require_active(authority.transition.as_ref())?;
        if record
            .get("suspended")
            .is_some_and(|value| value.as_bool() != Some(false))
        {
            return Err(revision_changed());
        }
        Ok(authority)
    }

    /// Compare the pinned active policy with a signed successor proposed by the admitted publisher.
    /// The caller is the trusted host supplying the current pin and executor-constructed scenarios.
    /// Comparison results describe the evaluator only and cannot activate a policy or authorise a command.
    pub fn compare_successor(
        &self,
        publisher: &SecurityContext,
        expected_revision: &str,
        envelope: &str,
        scenarios: &[Scenario<'_>],
        scenario_budget: ScenarioBudget,
        evaluation: EvaluationBudget,
    ) -> Result<ComparisonReport, StoreError> {
        let start = unix_microseconds().ok_or_else(unavailable)?;
        let now = u64::try_from(start.div_euclid(1_000_000)).map_err(|_| unavailable())?;
        self.require_current_context(publisher, now)?;
        let current = self.load_pinned_at(publisher, expected_revision, now)?;
        let successor = decode(envelope, self.trust, self.budget, now, KeyUse::Publish)?;
        successor.require_scope(publisher)?;
        if successor.transition.is_some() {
            return Err(StoreError::Forbidden(
                "security.policy.lifecycle_publication_required".into(),
            ));
        }
        if successor.publisher_id != publisher.actor().id() {
            return Err(StoreError::Forbidden(
                "actor is outside the signed publication scope".into(),
            ));
        }
        require_predecessor(
            Some(expected_revision),
            successor.previous_revision.as_deref(),
        )?;
        if successor.revision_digest() == expected_revision {
            return Err(revision_changed());
        }
        let report = comparison::compare(
            publisher,
            &current,
            &successor,
            scenarios,
            scenario_budget,
            evaluation,
            start,
        )?;
        let finish = self.checked_now(publisher)?;
        if finish >= successor.expires_at
            || successor
                .publication_deadline
                .is_some_and(|deadline| finish >= deadline)
        {
            return Err(revision_changed());
        }
        // Return a comparison only if the pinned head remains readable after evaluation.
        let retained = self.load_pinned_at(publisher, expected_revision, finish)?;
        PolicyEpoch::admit(publisher, &current)?.require_unchanged(&retained)?;
        Ok(report)
    }

    /// Resolve a signed revision pin against an independent checkpoint key.
    /// The returned anchor belongs in the host's separately protected state.
    pub fn load_checkpointed(
        &self,
        context: &SecurityContext,
        envelope: &str,
        trusted_checkpoint_key: &[u8],
        prior: Option<&CheckpointAnchor>,
    ) -> Result<(StoredAuthority, CheckpointAnchor), StoreError> {
        let now = self.checked_now(context)?;
        self.trust
            .require_independent_checkpoint_key(trusted_checkpoint_key)?;
        let checkpoint = verify_checkpoint(
            envelope,
            trusted_checkpoint_key,
            context,
            prior,
            self.budget.envelope_bytes,
            now,
        )?;
        let mut authority = self.load_pinned(context, checkpoint.revision())?;
        authority.expires_at = authority.expires_at.min(checkpoint.expires_at());
        if unix_seconds().ok_or_else(unavailable)? >= authority.expires_at {
            return Err(revision_changed());
        }
        Ok((authority, checkpoint.anchor().clone()))
    }

    /// Activate an exact signed successor. The trusted publication key delegates
    /// this operation to the actor named in the signed payload. The expected
    /// revision is independently pinned. Only deliberate first activation uses None.
    pub fn activate(
        &self,
        context: &SecurityContext,
        expected_current_revision: Option<&str>,
        envelope: &str,
    ) -> Result<String, StoreError> {
        self.activate_inner(context, expected_current_revision, envelope, None, None)
    }

    /// Publish a signed suspension, resumption or rollback with independent approval.
    /// Rollbacks always create a new head with the exact historical policy configuration.
    pub fn activate_lifecycle(
        &self,
        context: &SecurityContext,
        expected_current_revision: &str,
        envelope: &str,
        approval: LifecycleApproval<'_>,
    ) -> Result<String, StoreError> {
        self.activate_inner(
            context,
            Some(expected_current_revision),
            envelope,
            Some(approval),
            None,
        )
    }

    pub(crate) fn activate_exact_lifecycle(
        &self,
        context: &SecurityContext,
        expected_current_revision: &str,
        envelope: &str,
        approval: LifecycleApproval<'_>,
        transition: Transition,
    ) -> Result<String, StoreError> {
        self.activate_inner(
            context,
            Some(expected_current_revision),
            envelope,
            Some(approval),
            Some(transition),
        )
    }

    fn activate_inner(
        &self,
        context: &SecurityContext,
        expected_current_revision: Option<&str>,
        envelope: &str,
        proof: Option<LifecycleApproval<'_>>,
        expected_transition: Option<Transition>,
    ) -> Result<String, StoreError> {
        let expected_current_revision = expected_current_revision
            .map(RevisionId::parse)
            .transpose()?
            .map(RevisionId::as_str);
        let now = self.checked_now(context)?;
        let next = decode(envelope, self.trust, self.budget, now, KeyUse::Publish)?;
        next.require_scope(context)?;
        if expected_transition
            .as_ref()
            .is_some_and(|expected| next.transition.as_ref() != Some(expected))
        {
            return Err(StoreError::Forbidden(
                "security.policy.unexpected_lifecycle_action".into(),
            ));
        }
        if next.publisher_id != context.actor().id() {
            return Err(StoreError::Forbidden(
                "actor is outside the signed publication scope".into(),
            ));
        }
        let credential_expiry = u64::try_from(context.expires_at()).map_err(|_| unavailable())?;
        let mut deadline = credential_expiry
            .min(next.expires_at)
            .min(next.publication_deadline.unwrap_or(u64::MAX));
        match (&next.transition, proof.as_ref(), expected_current_revision) {
            (Some(_), Some(proof), Some(current)) => {
                let expiry = approval::verify(
                    self.trust,
                    proof,
                    context,
                    current,
                    next.revision_digest(),
                    now,
                )?;
                deadline = deadline.min(expiry);
            }
            (None, None, _) => {}
            _ => {
                return Err(StoreError::Forbidden(
                    "security.policy.lifecycle_publication_required".into(),
                ))
            }
        }
        let records = Records::new(self.graph, SECURITY_AUTHORITY);
        let id = self.head_id();
        let revision = next.revision_digest();
        if expected_current_revision != Some(revision) {
            require_predecessor(expected_current_revision, next.previous_revision.as_deref())?;
        }
        let mut stamp = json!({
            "revision": revision,
            "envelope": envelope,
            "published_by": context.actor().id(),
            "published_at": now,
            "suspended": next.transition.as_ref().is_some_and(Transition::suspended),
            "lifecycle_approval": proof.as_ref().map(|proof| proof.signed_envelope),
        });
        match records.get(context.scope(), &id) {
            Err(StoreError::NotFound) if expected_current_revision.is_none() => {
                stamp["id"] = json!(id);
                records.initialize_security_authority(context.scope(), &stamp, deadline)?;
            }
            Err(StoreError::NotFound) => return Err(revision_changed()),
            Err(error) => return Err(error),
            Ok(current) => {
                let current_revision = field(&current, "revision");
                if expected_current_revision != Some(current_revision)
                    && current_revision != revision
                {
                    return Err(revision_changed());
                }
                self.advance(
                    context, &records, &id, &current, &next, &stamp, now, deadline,
                )?;
            }
        }
        Ok(next.revision_digest)
    }

    #[allow(clippy::too_many_arguments)] // Keep the policy transition and atomic deadline inputs explicit.
    fn advance(
        &self,
        context: &SecurityContext,
        records: &Records<'_, G>,
        id: &str,
        current: &Value,
        next: &StoredAuthority,
        stamp: &Value,
        now: u64,
        deadline: u64,
    ) -> Result<(), StoreError> {
        let previous = RevisionId::parse(field(current, "revision"))?.as_str();
        let historical = verify_previous(
            field(current, "envelope"),
            self.trust,
            self.budget,
            context,
            previous,
            now,
        )?;
        if previous == next.revision_digest() {
            if next.transition.is_some()
                && (current["lifecycle_approval"] != stamp["lifecycle_approval"]
                    || current["envelope"] != stamp["envelope"])
            {
                return Err(revision_changed());
            }
            // Exact already-active retry after an ambiguous acknowledgement.
            return Ok(());
        }
        require_predecessor(Some(previous), next.previous_revision.as_deref())?;
        if let Some(transition) = &next.transition {
            suspension::require_matching_state(
                transition,
                historical
                    .transition
                    .as_ref()
                    .is_some_and(Transition::suspended),
                &historical.configuration_digest,
                &next.configuration_digest,
            )?;
            if let Transition::Rollback { target_revision } = transition {
                if historical.containment != next.containment
                    || historical.external_sharing != next.external_sharing
                {
                    return Err(StoreError::Forbidden(
                        "security.policy.rollback_cannot_change_containment".into(),
                    ));
                }
                if historical.delegation_digest != next.delegation_digest {
                    return Err(StoreError::Forbidden(
                        "security.policy.rollback_cannot_change_delegation".into(),
                    ));
                }
                rollback::require_ancestor(
                    self.graph,
                    context,
                    self.trust,
                    self.budget,
                    now,
                    previous,
                    &historical,
                    target_revision,
                    &next.configuration_digest,
                )?;
            }
        } else {
            suspension::require_active(historical.transition.as_ref())?;
        }
        records.archive_revision_guarded(
            context.scope(),
            id,
            RevisionGuard {
                expected_revision: previous,
                expires_at_unix_seconds: Some(deadline),
            },
            stamp,
            SECURITY_AUTHORITY_REVISION,
            &json!({
                "id": previous,
                "revision": previous,
                "successor": next.revision_digest(),
                "envelope": field(current, "envelope"),
                "archived_by": context.actor().id(),
                "lifecycle_approval": current["lifecycle_approval"],
            }),
        )?;
        Ok(())
    }

    fn checked_now(&self, context: &SecurityContext) -> Result<u64, StoreError> {
        let now = unix_seconds().ok_or_else(unavailable)?;
        self.require_current_context(context, now)?;
        Ok(now)
    }

    fn require_current_context(
        &self,
        context: &SecurityContext,
        now: u64,
    ) -> Result<(), StoreError> {
        if self.book_id != context.scope().book_id.as_str() {
            return Err(StoreError::Forbidden(
                "publication key is outside the admitted Book".into(),
            ));
        }
        if let PublicationTrust::Book(keys) = self.trust {
            keys.domain().require_context(context)?;
        }
        context
            .require_current(i64::try_from(now).map_err(|_| unavailable())?)
            .map_err(|_| {
                StoreError::Forbidden("authority authentication is unavailable or expired".into())
            })
    }

    fn head_id(&self) -> String {
        security_authority_head_id(self.book_id)
    }
}

fn unavailable() -> StoreError {
    StoreError::Graph("trusted clock is unavailable for authority publication".into())
}
