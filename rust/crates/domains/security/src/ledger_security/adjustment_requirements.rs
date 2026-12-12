//! Bind a separately authorised adjustment to the source document and exact journal command.

use std::collections::BTreeSet;

use serde_json::{json, Map, Value};
use vimbai_common::Money;
use vimbai_store::{journal_security::JournalSecurityGuard, read::refused, StoreError};

use crate::{
    book_security::access_requirements,
    context::{action::Action, builder::SecurityContext, resource::Resource},
    evaluation::{EvaluationBudget, ProtectedRequest},
    foundation::{results, validation::identifier},
    monetary_security::{
        contract::journal_policy_total, precision::input_validation::check_journal_amounts,
    },
    policies::registry::StoredAuthority,
};

/// Derive this evidence from the loaded reconciliation and the ledger's validated debit total.
pub struct ReconciliationAdjustment<'a> {
    pub source_id: &'a str,
    pub posting: &'a Value,
    pub debit_total: &'a Money,
}

pub fn authorise(
    context: &SecurityContext,
    authority: &StoredAuthority,
    adjustment: ReconciliationAdjustment<'_>,
    budget: EvaluationBudget,
    key: &str,
) -> Result<JournalSecurityGuard, StoreError> {
    let ReconciliationAdjustment {
        source_id,
        posting,
        debit_total,
    } = adjustment;
    identifier(source_id).map_err(results::invalid)?;
    if posting["source_module"].as_str() != Some("Bank Reconciliation")
        || posting["status"].as_str() != Some("posted")
        || posting
            .get("reverses_entry_id")
            .is_some_and(|value| !value.is_null())
        || posting["source_document_id"].as_str() != Some(source_id)
    {
        return Err(refused("security.adjustment.source_binding_required"));
    }
    check_journal_amounts(posting, budget.decimal_digits)?;
    let command =
        serde_json::to_vec(posting).map_err(|_| refused("security.adjustment.invalid_encoding"))?;
    let resource = Resource::new(context.scope().book_id.clone(), source_id.into())
        .map_err(results::invalid)?;
    let action = Action::new("adjust".into()).map_err(results::invalid)?;
    let attributes = Map::from_iter([
        (
            "amount".into(),
            json!(journal_policy_total(debit_total, budget.decimal_digits)?),
        ),
        ("entry_date".into(), posting["entry_date"].clone()),
        ("source_module".into(), posting["source_module"].clone()),
    ]);
    let decimals = BTreeSet::from(["amount".into()]);
    let request = ProtectedRequest::from_executor(
        "journal",
        &resource,
        &action,
        &command,
        &attributes,
        &decimals,
    )
    .map_err(results::invalid)?;
    access_requirements::authorise_with_key(context, authority, &request, budget, key)
}
