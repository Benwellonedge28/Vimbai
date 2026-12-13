//! Shared engine behind the legacy simulation entry point and complete policy simulation.

use std::num::NonZeroUsize;

use serde_json::{json, Value};
use vimbai_store::{
    read::{field, refused, text},
    BookScope, Graph, StoreError,
};

use super::{applicable_policies, combining, request::SimulationFacts};
use crate::{
    access_evidence::{persistence, subject},
    context::{actor::Actor, builder::SecurityContext},
    policies::versioning::revision::policy_revision,
};

/// Simulate every applicable policy with strict facts and classifications.
/// The caller sets a work budget. Exceeding it returns a refusal before recording a result.
pub fn simulate_all_applicable(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    payload: &Value,
    policy_budget: NonZeroUsize,
) -> Result<Value, StoreError> {
    simulate(graph, scope, payload, Some(policy_budget), None)
}

/// Record the actor separately when a trusted host has admitted this request.
/// The evaluated subject and attributes retain their simulation semantics.
pub fn simulate_admitted(
    graph: &(impl Graph + ?Sized),
    context: &SecurityContext,
    payload: &Value,
    policy_budget: Option<NonZeroUsize>,
) -> Result<Value, StoreError> {
    let now = vimbai_common::clock::unix_seconds()
        .ok_or_else(|| StoreError::Graph("security evidence clock unavailable".into()))?;
    let at = i64::try_from(now)
        .map_err(|_| StoreError::Graph("security evidence clock unavailable".into()))?;
    context
        .require_current(at)
        .map_err(|error| StoreError::Forbidden(error.code().into()))?;
    simulate(
        graph,
        context.scope(),
        payload,
        policy_budget,
        Some((context.actor(), now, context.organisation().id())),
    )
}

pub(crate) fn simulate(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    payload: &Value,
    policy_budget: Option<NonZeroUsize>,
    admission: Option<(&Actor, u64, Option<&str>)>,
) -> Result<Value, StoreError> {
    let subject = subject::simulated_user(payload)?;
    let resource = text(payload, "resource");
    let strict = policy_budget.is_some();
    if strict && resource.trim().is_empty() {
        return Err(refused("resource is required"));
    }
    let facts = SimulationFacts::from_payload(payload, strict)?;
    let policies = applicable_policies::load(graph, scope, &resource, policy_budget)?;

    let decision = combining::decide(&policies, &facts, strict)?;
    let ids: Vec<&str> = policies.iter().map(|policy| field(policy, "id")).collect();
    let mut fields = json!({
        "id": vimbai_common::ids::service_id(),
        "subject_user_id": subject,
        "resource": resource,
        "policy_id": ids.first().copied().unwrap_or_default(),
        "policy_ids": ids,
        "policy_revisions": policies.iter().map(policy_revision).collect::<Vec<_>>(),
        "policy_model": if strict { "all_applicable" } else { "legacy" },
        "evaluation_mode": "simulation",
        "user_roles": facts.roles,
        "user_clearance": facts.clearance,
        "mfa_verified": facts.mfa,
        "source_ip": facts.source_ip,
        "granted": decision.granted(),
        "timestamp": text(payload, "timestamp"),
        "reason": decision.explanation(),
        "reason_codes": decision.reasons(),
    });
    if let Some((actor, recorded_at, organisation)) = admission {
        fields["actor_user_id"] = json!(actor.id());
        fields["evidence_organisation_id"] = json!(organisation);
        return persistence::record_simulation(graph, scope, fields, Some(recorded_at));
    }
    persistence::record_simulation(graph, scope, fields, None)
}

use vimbai_abac::EvaluationContext;

use crate::{context::transaction_context::TransactionContext, foundation::errors::SecurityError};

use super::{
    adapters::{abac, identity, rbac, tenancy},
    applicable_policies::{AuthoritySnapshot, EvaluationBudget},
    combining::Composition,
    decision::{DecisionReason, ProtectedDecision, Verdict},
    request::ProtectedRequest,
};

/// Compose three policy authorities from executor-provided, consistently loaded state.
/// The result alone has no power to apply a mutation.
pub fn evaluate_protected(
    context: &SecurityContext,
    request: &ProtectedRequest<'_>,
    authority: &AuthoritySnapshot<'_>,
    budget: EvaluationBudget,
    now_micros: i64,
) -> Result<ProtectedDecision, SecurityError> {
    let now_seconds = identity::require_current(context, now_micros)?;
    tenancy::require_authority(context, authority.organisation, authority.revision)?;
    if authority
        .valid_until_unix_seconds
        .is_some_and(|expiry| u64::try_from(now_seconds).map_or(true, |now| now >= expiry))
    {
        return Err(SecurityError::PolicySnapshotChanged);
    }
    let binding = TransactionContext::for_actor(
        context,
        request.resource.clone(),
        request.action.clone(),
        authority.revision.clone(),
        request.canonical_command,
        now_seconds,
    )?;
    let composition = compose(context, request, authority, budget, now_micros, now_seconds);
    Ok(ProtectedDecision {
        binding,
        resource_type: request.permission.resource.clone(),
        verdict: composition.verdict,
        reason: composition.reason,
        obligations: composition.obligations,
    })
}

fn compose(
    context: &SecurityContext,
    request: &ProtectedRequest<'_>,
    authority: &AuthoritySnapshot<'_>,
    budget: EvaluationBudget,
    now_micros: i64,
    now_seconds: i64,
) -> Composition {
    // Reserve the Book scan before evaluating the ABAC rules. The rule input
    // consists of the complete snapshot for this Book.
    let Some(remaining) = budget.rules.get().checked_sub(authority.book_rules.len()) else {
        return Composition::stop(
            Verdict::Indeterminate,
            DecisionReason::EvaluationBudgetExhausted,
        );
    };
    let namespace = tenancy::authority_namespace(&context.scope().book_id, authority.organisation);
    let Some(role) = rbac::baseline(
        authority.rbac,
        context.actor().id(),
        namespace.as_ref(),
        &request.permission.as_string(),
        now_micros,
    ) else {
        return Composition::stop(Verdict::Indeterminate, DecisionReason::InvalidEvidence);
    };
    if !role.allowed {
        return Composition::stop(Verdict::Deny, DecisionReason::BaselinePermissionMissing);
    }
    let step_up = match combining::book_rules(authority, request, context, &role, now_seconds) {
        Ok(step_up) => step_up,
        Err(decision) => return decision,
    };
    let scope = EvaluationContext::new(namespace.as_ref(), &request.permission.resource)
        .with_subject(context.actor().id())
        .with_action(request.action.name());
    if !matches!(
        authority.abac.default_effect,
        vimbai_abac::Effect::Allow | vimbai_abac::Effect::Deny
    ) {
        return Composition::stop(Verdict::Indeterminate, DecisionReason::InvalidEvidence);
    }
    let Some(attributes) = abac::restrictions(
        authority.abac,
        scope,
        request.attributes,
        request.decimal_fields,
        budget.decimal_digits,
        remaining,
    ) else {
        return Composition::stop(
            Verdict::Indeterminate,
            DecisionReason::EvaluationBudgetExhausted,
        );
    };
    combining::finish(&attributes, authority.abac.default_effect, step_up)
}
