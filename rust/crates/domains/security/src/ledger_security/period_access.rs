//! Authorise a financial period transition against the active Book policy.

use std::collections::BTreeSet;

use serde_json::{json, Value};
use vimbai_common::clock::unix_microseconds;
use vimbai_store::{
    journal_security::JournalSecurityGuard,
    protected_period::PeriodOperation,
    read::{field, refused},
    StoreError,
};

use crate::{
    context::{action::Action, builder::SecurityContext, resource::Resource},
    evaluation::{evaluate_protected, EvaluationBudget, ProtectedRequest},
    obligations::satisfaction,
    policies::registry::StoredAuthority,
};

use super::evidence_binding;

pub(crate) fn authorise(
    context: &SecurityContext,
    authority: &StoredAuthority,
    operation: PeriodOperation,
    fields: &Value,
    budget: EvaluationBudget,
    idempotency_key: &str,
) -> Result<JournalSecurityGuard, StoreError> {
    let period = field(fields, "period");
    let resource = Resource::new(context.scope().book_id.clone(), period.to_owned())
        .map_err(|error| refused(error.code()))?;
    let action =
        Action::new(operation.action().to_owned()).map_err(|error| refused(error.code()))?;
    let canonical = operation.canonical(fields)?;
    let date = match operation {
        PeriodOperation::Close => field(fields, "closes_on"),
        PeriodOperation::Reopen => field(fields, "reopened_on"),
    };
    let attributes = serde_json::Map::from_iter([
        ("period".to_owned(), json!(period)),
        ("effective_date".to_owned(), json!(date)),
    ]);
    let decimal_attributes = BTreeSet::new();
    let request = ProtectedRequest::from_executor(
        "period",
        &resource,
        &action,
        &canonical,
        &attributes,
        &decimal_attributes,
    )
    .map_err(|error| refused(error.code()))?;
    let now = unix_microseconds()
        .ok_or_else(|| StoreError::Graph("period authorisation clock unavailable".into()))?;
    let snapshot = authority.for_context(context)?;
    let decision = evaluate_protected(context, &request, &snapshot, budget, now)
        .map_err(|error| StoreError::Forbidden(error.code().into()))?;
    if satisfaction::needs_approval(&decision)? {
        return Err(StoreError::Forbidden(
            "period change requires unsatisfied approval".into(),
        ));
    }
    evidence_binding::prepare(context, &request, authority, now, idempotency_key)
}
