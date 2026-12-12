//! Collect all policy refusals in the query's deterministic order.

use serde_json::Value;
use vimbai_store::StoreError;

use super::{conditions, decision::SimulationDecision, default_deny, request::SimulationFacts};

pub(super) fn decide(
    policies: &[Value],
    facts: &SimulationFacts,
    strict: bool,
) -> Result<SimulationDecision, StoreError> {
    let mut reasons = Vec::new();
    for policy in policies {
        for reason in conditions::refusals(facts, policy, strict)? {
            if !reasons.contains(&reason) {
                reasons.push(reason);
            }
        }
    }
    if policies.is_empty() {
        reasons.push(default_deny::NO_POLICY);
    }
    Ok(SimulationDecision::new(reasons))
}

use vimbai_abac::{Decision, Effect};
use vimbai_rbac::Decision as RoleDecision;

use crate::{
    context::builder::SecurityContext,
    policies::inheritance::{conflicts::Restrictions, restrictions},
};

use super::{
    applicable_policies::AuthoritySnapshot,
    conditions::{
        authentication_assurance, classification, device_assurance, network_restrictions,
        resource_scope, temporal,
    },
    decision::{DecisionReason, Verdict},
    indeterminate,
    obligations::{self, Obligation},
    request::ProtectedRequest,
};

pub(super) struct Composition {
    pub(super) verdict: Verdict,
    pub(super) reason: Option<DecisionReason>,
    pub(super) obligations: Vec<Obligation>,
}

impl Composition {
    pub(super) fn stop(verdict: Verdict, reason: DecisionReason) -> Self {
        Self {
            verdict,
            reason: Some(reason),
            obligations: Vec::new(),
        }
    }
}

pub(super) fn book_rules(
    authority: &AuthoritySnapshot<'_>,
    request: &ProtectedRequest<'_>,
    context: &SecurityContext,
    role: &RoleDecision,
    now: i64,
) -> Result<bool, Composition> {
    let mut outcome = Restrictions::default();
    for rule in authority.book_rules {
        if !resource_scope::applies(
            rule,
            &request.permission.resource,
            request.resource.id(),
            request.action.name(),
        ) {
            continue;
        }
        match temporal::applies(now, rule.valid_from_seconds, rule.expires_at_seconds) {
            Some(true) => outcome.matched(rule.layer),
            Some(false) => continue,
            None => {
                outcome.invalid();
                continue;
            }
        }
        outcome.deny_if(
            restrictions::denies(rule, role)
                || !device_assurance::satisfies(rule.require_device, context)
                || !network_restrictions::allows_verified_address(
                    &rule.verified_addresses,
                    context,
                ),
        );
        outcome.needs_step_up_if(!authentication_assurance::has_required_factor(
            rule.require_mfa,
            context,
        ));

        if let Some(required) = &rule.minimum_classification {
            let evidence = authority.classification.map(|(registry, assignment)| {
                classification::meets_requirement(registry, assignment, context.scope(), required)
            });
            match evidence {
                Some(Ok(true)) => {}
                Some(Ok(false)) => outcome.deny_if(true),
                None | Some(Err(_)) => outcome.invalid(),
            }
        }
    }
    outcome
        .resolve()
        .map_err(|(verdict, reason)| Composition::stop(verdict, reason))
}

pub(super) fn finish(abac: &Decision, default: Effect, step_up: bool) -> Composition {
    if abac
        .evaluations
        .iter()
        .any(|outcome| outcome.triggered && outcome.effect == Effect::Deny)
    {
        return Composition::stop(Verdict::Deny, DecisionReason::AttributeDeny);
    }
    if abac
        .evaluations
        .iter()
        .any(indeterminate::invalid_comparison)
    {
        return Composition::stop(Verdict::Indeterminate, DecisionReason::InvalidEvidence);
    }
    let explicit_allow = abac
        .evaluations
        .iter()
        .any(|outcome| outcome.effect == Effect::Allow && outcome.triggered);
    if default != Effect::Allow && !explicit_allow {
        return Composition::stop(Verdict::Deny, DecisionReason::AttributeGrantMissing);
    }
    let Some(obligations) = obligations::parse(&abac.obligations) else {
        return Composition::stop(Verdict::Indeterminate, DecisionReason::InvalidEvidence);
    };
    let verdict = if step_up {
        Verdict::StepUpRequired
    } else if obligations.contains(&Obligation::Approval) {
        Verdict::ApprovalRequired
    } else {
        Verdict::Permit
    };
    Composition {
        verdict,
        reason: None,
        obligations,
    }
}
