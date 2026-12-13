//! Authorise the exact inverse of an identified, verified journal entry.

use std::collections::BTreeSet;

use serde_json::{json, Value};
use vimbai_common::{clock::unix_microseconds, Money};
use vimbai_store::{
    journal_reversal::JournalReversalTarget, journal_security::JournalSecurityGuard, read::field,
    StoreError,
};

use crate::{
    context::{action::Action, builder::SecurityContext, resource::Resource},
    evaluation::{evaluate_protected, EvaluationBudget, ProtectedRequest},
    foundation::results,
    monetary_security::{
        contract::journal_policy_total, precision::input_validation::check_journal_amounts,
    },
    obligations::satisfaction,
    policies::registry::StoredAuthority,
};

use super::evidence_binding;

pub fn authorise_reversal(
    context: &SecurityContext,
    authority: &StoredAuthority,
    target: &JournalReversalTarget,
    posting: &Value,
    debit_total: &Money,
    budget: EvaluationBudget,
    idempotency_key: &str,
) -> Result<JournalSecurityGuard, StoreError> {
    check_journal_amounts(posting, budget.decimal_digits)?;
    let canonical = target.canonical(posting)?;
    let resource = Resource::new(
        context.scope().book_id.clone(),
        target.entry_id().to_owned(),
    )
    .map_err(results::invalid)?;
    let action = Action::new("reverse".into()).map_err(results::invalid)?;
    let attributes = serde_json::Map::from_iter([
        (
            "amount".to_owned(),
            json!(journal_policy_total(debit_total, budget.decimal_digits)?),
        ),
        ("entry_date".to_owned(), json!(field(posting, "entry_date"))),
        (
            "source_module".to_owned(),
            json!(field(posting, "source_module")),
        ),
        ("original_entry_id".to_owned(), json!(target.entry_id())),
    ]);
    let decimal_fields = BTreeSet::from(["amount".to_owned()]);
    let request = ProtectedRequest::from_executor(
        "journal",
        &resource,
        &action,
        &canonical,
        &attributes,
        &decimal_fields,
    )
    .map_err(results::invalid)?;
    let now = unix_microseconds()
        .ok_or_else(|| StoreError::Graph("reversal authorisation clock unavailable".into()))?;
    let snapshot = authority.for_context(context)?;
    let decision = evaluate_protected(context, &request, &snapshot, budget, now)
        .map_err(|error| StoreError::Forbidden(error.code().into()))?;
    if satisfaction::needs_approval(&decision)? {
        return Err(StoreError::Forbidden(
            "journal reversal requires unsatisfied approval".into(),
        ));
    }
    evidence_binding::prepare(context, &request, authority, now, idempotency_key)?.with_reversal(
        context.scope(),
        target.clone(),
        posting,
    )
}
