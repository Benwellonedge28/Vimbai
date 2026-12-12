//! Authorise an exact ledger read and enter the native consistency boundary.

use std::collections::BTreeSet;

use serde_json::{json, Value};
use vimbai_store::{
    protected_ledger_read::{LedgerRead, LedgerResource},
    read::refused,
    Graph, StoreError,
};

use crate::{
    book_security::access_requirements,
    context::{action::Action, builder::SecurityContext, resource::Resource},
    evaluation::{EvaluationBudget, ProtectedRequest},
    foundation::validation::identifier,
    policies::registry::StoredAuthority,
    resource_security::pagination::PageBudget,
};

use super::projection_disclosure;

pub struct JournalPage<'a> {
    pub after: Option<&'a str>,
    pub start_date: Option<&'a str>,
    pub end_date: Option<&'a str>,
    pub rows: PageBudget,
}

pub fn read_entry(
    graph: &(impl Graph + ?Sized),
    context: &SecurityContext,
    authority: &StoredAuthority,
    id: &str,
    line_budget: PageBudget,
    evaluation_budget: EvaluationBudget,
) -> Result<Value, StoreError> {
    execute(
        graph,
        context,
        authority,
        LedgerRead {
            resource: LedgerResource::Journal,
            target: Some(id),
            after: None,
            start_date: None,
            end_date: None,
            row_probe: 2,
            line_probe: Some(line_budget.probe()?),
        },
        evaluation_budget,
    )
}

pub fn read_entries(
    graph: &(impl Graph + ?Sized),
    context: &SecurityContext,
    authority: &StoredAuthority,
    query: JournalPage<'_>,
    evaluation_budget: EvaluationBudget,
) -> Result<Value, StoreError> {
    let dates = [query.start_date, query.end_date];
    if dates
        .into_iter()
        .flatten()
        .any(|date| date.len() != 10 || vimbai_common::dates::day_of(date).is_none())
        || matches!((query.start_date, query.end_date), (Some(from), Some(until)) if from > until)
    {
        return Err(refused("invalid journal disclosure date range"));
    }
    execute(
        graph,
        context,
        authority,
        LedgerRead {
            resource: LedgerResource::Journal,
            target: None,
            after: query.after,
            start_date: query.start_date,
            end_date: query.end_date,
            row_probe: query.rows.probe()?,
            line_probe: None,
        },
        evaluation_budget,
    )
}

pub(super) fn execute(
    graph: &(impl Graph + ?Sized),
    context: &SecurityContext,
    authority: &StoredAuthority,
    read: LedgerRead<'_>,
    budget: EvaluationBudget,
) -> Result<Value, StoreError> {
    for value in [read.target, read.after].into_iter().flatten() {
        identifier(value).map_err(|error| refused(error.code()))?;
    }
    let scope = context.scope();
    let resource = Resource::new(
        scope.book_id.clone(),
        read.target.unwrap_or("collection").to_owned(),
    )
    .map_err(|error| refused(error.code()))?;
    let action = Action::new(read.action().to_owned()).map_err(|error| refused(error.code()))?;
    let fields = serde_json::Map::from_iter([
        ("target".to_owned(), json!(read.target)),
        ("start_date".to_owned(), json!(read.start_date)),
        ("end_date".to_owned(), json!(read.end_date)),
    ]);
    let decimal_fields = BTreeSet::new();
    let command = read.canonical();
    let request = ProtectedRequest::from_executor(
        read.resource.resource_type(),
        &resource,
        &action,
        &command,
        &fields,
        &decimal_fields,
    )
    .map_err(|error| refused(error.code()))?;
    let guard = access_requirements::authorise(context, authority, &request, budget)?;
    let rows = graph.store_read_protected_ledger(scope, read, &guard)?;
    projection_disclosure::disclose(scope, &read, rows)
}
