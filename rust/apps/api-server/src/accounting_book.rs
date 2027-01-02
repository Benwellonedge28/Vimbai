//! accounting-service on HTTP: the chart of accounts, the journal, and the reports over it.

use ::payroll::payroll_runs::{registry as pay_runs, revision as pay_run_moves};
use accounting::accruals;
use accounting::aged_payables;
use accounting::aged_receivables;
use accounting::bad_debts;
use accounting::bank_reconciliation;
use accounting::bookkeeping as papers;
use accounting::chart::hierarchy as account_groups;
use accounting::depreciation;
use accounting::doubtful_debts;
use accounting::expenses;
use accounting::find;
use accounting::foreign_currency::functional_currency;
use accounting::fx_revaluation;
use accounting::fx_settlement;
use accounting::ledger_book as book;
use accounting::ledger_checks;
use accounting::measures;
use accounting::opening_balances;
use accounting::payroll;
use accounting::periods;
use accounting::periods::{fiscal_year, other_calendars, working_days};
use accounting::progress as progress_service;
use accounting::repeating_entries;
use accounting::stock_adjustments;
use accounting::subsidiary_journals as journals;
use accounting::tax;
use accounting::tax_ledger as tax_ledger_service;
use accounting::taxes;
use accounting::year_end_close;
use axum::{
    extract::{Path, RawQuery, State},
    http::HeaderMap,
    response::{IntoResponse, Response},
    routing::{delete, get, post},
    Json, Router,
};
use common::clock::moment;
use serde_json::{json, Value};
use store::protected_ledger_read::LedgerResource;
use store::read::text;
use vimbai_books::configuration::{
    economic_events, places, reporting_standard, sale_terms, time_zone,
};

use crate::records::{answer, query_object, scope_of, GraphHandle};

type GraphState = State<GraphHandle>;
type LedgerReadMode = Option<axum::Extension<crate::journal_trust::JournalMode>>;

fn body_of(payload: Option<Json<Value>>) -> Value {
    payload
        .map(|Json(value)| value)
        .unwrap_or_else(|| json!({}))
}

async fn create_account(
    State(graph): GraphState,
    headers: HeaderMap,
    payload: Option<Json<Value>>,
) -> Response {
    let scope = match scope_of(&headers) {
        Ok(scope) => scope,
        Err(response) => return *response,
    };
    answer(book::create_account(
        graph.as_ref(),
        &scope,
        &body_of(payload),
    ))
}

/// `POST /accounts/reclassify`: move an account's balance on a day to another account of its kind, by a posted transfer.
async fn reclassify_account(
    State(graph): GraphState,
    headers: HeaderMap,
    payload: Option<Json<Value>>,
) -> Response {
    let scope = match scope_of(&headers) {
        Ok(scope) => scope,
        Err(response) => return *response,
    };
    answer(book::reclassify(graph.as_ref(), &scope, &body_of(payload)))
}

async fn list_accounts(
    State(graph): GraphState,
    headers: HeaderMap,
    RawQuery(query): RawQuery,
    mode: LedgerReadMode,
) -> Response {
    if let Some(response) = crate::journal_read::protected_response(
        &graph,
        &headers,
        mode,
        LedgerResource::Account,
        None,
        query.as_deref(),
    ) {
        return response;
    }
    let scope = match scope_of(&headers) {
        Ok(scope) => scope,
        Err(response) => return *response,
    };
    answer(book::list_accounts(graph.as_ref(), &scope))
}

async fn get_account(
    State(graph): GraphState,
    headers: HeaderMap,
    Path(account_number): Path<String>,
    mode: LedgerReadMode,
) -> Response {
    if let Some(response) = crate::journal_read::protected_response(
        &graph,
        &headers,
        mode,
        LedgerResource::Account,
        Some(&account_number),
        None,
    ) {
        return response;
    }
    let scope = match scope_of(&headers) {
        Ok(scope) => scope,
        Err(response) => return *response,
    };
    answer(book::get_account(graph.as_ref(), &scope, &account_number))
}

async fn update_account(
    State(graph): GraphState,
    headers: HeaderMap,
    Path(account_number): Path<String>,
    payload: Option<Json<Value>>,
) -> Response {
    let scope = match scope_of(&headers) {
        Ok(scope) => scope,
        Err(response) => return *response,
    };
    answer(book::update_account(
        graph.as_ref(),
        &scope,
        &account_number,
        &body_of(payload),
    ))
}

async fn delete_account(
    State(graph): GraphState,
    headers: HeaderMap,
    Path(account_number): Path<String>,
) -> Response {
    let scope = match scope_of(&headers) {
        Ok(scope) => scope,
        Err(response) => return *response,
    };
    answer(book::delete_account(
        graph.as_ref(),
        &scope,
        &account_number,
    ))
}

async fn period_activity(
    State(graph): GraphState,
    headers: HeaderMap,
    Path(account_number): Path<String>,
    RawQuery(query): RawQuery,
    mode: LedgerReadMode,
) -> Response {
    if let Some(response) = crate::journal_read::account_report_response(
        &graph,
        &headers,
        mode,
        book::SnapshotReport::AccountPeriodActivity,
        &account_number,
        query.as_deref(),
    ) {
        return response;
    }
    let scope = match scope_of(&headers) {
        Ok(scope) => scope,
        Err(response) => return *response,
    };
    answer(book::account_period_activity(
        graph.as_ref(),
        &scope,
        &account_number,
        &query_object(query.as_deref()),
    ))
}

/// Execute a manual journal using the trusted Book context and a verified authority
/// snapshot supplied by the calling application.
pub fn post_protected_journal(
    graph: &(impl store::Graph + ?Sized),
    context: &security_services::context::builder::SecurityContext,
    authority: &security_services::policies::registry::StoredAuthority,
    payload: &Value,
    idempotency_key: &str,
    budget: security_services::evaluation::EvaluationBudget,
) -> Result<Value, store::StoreError> {
    post_protected_journal_with_limits(
        graph,
        context,
        authority,
        payload,
        idempotency_key,
        budget,
        None,
    )
}

fn post_protected_journal_with_limits(
    graph: &(impl store::Graph + ?Sized),
    context: &security_services::context::builder::SecurityContext,
    authority: &security_services::policies::registry::StoredAuthority,
    payload: &Value,
    idempotency_key: &str,
    budget: security_services::evaluation::EvaluationBudget,
    limits: Option<security_services::monetary_security::resources::JournalAmountLimits>,
) -> Result<Value, store::StoreError> {
    with_journal_request(
        context,
        payload,
        budget,
        limits,
        "post",
        |posting, request, approval| {
            let guard =
                security_services::ledger_security::contract::authorise_reviewed_manual_journal(
                    context,
                    request,
                    authority,
                    budget,
                    idempotency_key,
                    approval,
                )?;
            book::create_protected_entry(graph, context.scope(), posting, &guard)
        },
    )
}

pub(crate) fn with_journal_request<T>(
    context: &security_services::context::builder::SecurityContext,
    payload: &Value,
    budget: security_services::evaluation::EvaluationBudget,
    limits: Option<security_services::monetary_security::resources::JournalAmountLimits>,
    action: &str,
    use_request: impl FnOnce(
        &Value,
        &security_services::evaluation::ProtectedRequest<'_>,
        Option<&str>,
    ) -> Result<T, store::StoreError>,
) -> Result<T, store::StoreError> {
    use security_services::{
        context::{action::Action, resource::Resource},
        evaluation::ProtectedRequest,
        monetary_security::{contract::journal_policy_total, validation::check_manual_journal},
    };
    use std::collections::BTreeSet;

    check_manual_journal(payload, budget.decimal_digits, limits)?;
    let mut posting = payload.clone();
    let fields = posting
        .as_object_mut()
        .ok_or_else(|| store::read::refused("protected journal command must be an object"))?;
    for (name, expected) in [("status", "posted"), ("source_module", "Manual")] {
        if fields
            .get(name)
            .is_some_and(|provided| provided.as_str() != Some(expected))
        {
            return Err(store::read::refused(
                "protected manual journal has incompatible posting metadata",
            ));
        }
        fields.insert(name.to_owned(), json!(expected));
    }
    let approval = match fields.remove("security_approval") {
        None => None,
        Some(Value::String(value)) if !value.is_empty() => Some(value),
        Some(_) => {
            return Err(store::read::refused(
                "journal security approval must be an encoded signed envelope",
            ))
        }
    };
    let amount = book::protected_journal_amount(&posting)?;
    let canonical = serde_json::to_vec(&posting)
        .map_err(|_| store::read::refused("protected journal command cannot be encoded"))?;
    let attributes = serde_json::Map::from_iter([
        (
            "amount".to_owned(),
            json!(journal_policy_total(&amount, budget.decimal_digits)?),
        ),
        (
            "entry_date".to_owned(),
            json!(store::read::field(&posting, "entry_date")),
        ),
        ("source_module".to_owned(), json!("Manual")),
    ]);
    let decimals = BTreeSet::from(["amount".to_owned()]);
    let resource = Resource::new(context.scope().book_id.clone(), "manual-journal".into())
        .map_err(|error| store::read::refused(error.code()))?;
    let action = Action::new(action.into()).map_err(|error| store::read::refused(error.code()))?;
    let request = ProtectedRequest::from_executor(
        "journal",
        &resource,
        &action,
        &canonical,
        &attributes,
        &decimals,
    )
    .map_err(|error| store::read::refused(error.code()))?;
    use_request(&posting, &request, approval.as_deref())
}

async fn create_entry(
    State(graph): GraphState,
    mode: Option<axum::Extension<crate::journal_trust::JournalMode>>,
    headers: HeaderMap,
    payload: Option<Json<Value>>,
) -> Response {
    use crate::journal_trust::{self, JournalMode};

    let book_id = match journal_trust::requested_book(&headers) {
        Ok(book_id) => book_id,
        Err(error) => return answer(Err(error)),
    };
    let mode = match mode {
        Some(axum::Extension(mode)) => Ok(mode),
        None => journal_trust::mode(graph.as_ref(), book_id),
    };
    match mode {
        Ok(JournalMode::Legacy) => {
            let scope = match scope_of(&headers) {
                Ok(scope) => scope,
                Err(response) => return *response,
            };
            answer(book::create_entry(
                graph.as_ref(),
                &scope,
                &body_of(payload),
            ))
        }
        Ok(JournalMode::Protected(trust)) => {
            post_with_trusted_authority(&graph, &headers, book_id, &body_of(payload), &trust)
        }
        Err(error) => answer(Err(error)),
    }
}

fn post_with_trusted_authority(
    graph: &GraphHandle,
    headers: &HeaderMap,
    book_id: &str,
    payload: &Value,
    trust: &crate::journal_trust::JournalTrust,
) -> Response {
    let (context, key) =
        match crate::journal_workflow::trusted_journal_admission(graph, headers, book_id) {
            Ok(admission) => admission,
            Err(response) => return *response,
        };
    if store::read::field(payload, "status") != "posted" {
        return answer(Err(store::read::refused(
            "protected manual journal requires explicit posted status",
        )));
    }
    let authority = match trust.load(graph.as_ref(), &context) {
        Ok(authority) => authority,
        Err(error @ store::StoreError::Conflict(_)) => return answer(Err(error)),
        Err(_) => return answer(Err(crate::journal_trust::unavailable())),
    };
    answer(post_protected_journal_with_limits(
        graph.as_ref(),
        &context,
        &authority,
        payload,
        key,
        trust.evaluation_budget,
        Some(trust.journal_amount_limits),
    ))
}

async fn list_entries(
    State(graph): GraphState,
    headers: HeaderMap,
    RawQuery(query): RawQuery,
    mode: LedgerReadMode,
) -> Response {
    if let Some(response) = crate::journal_read::protected_response(
        &graph,
        &headers,
        mode,
        LedgerResource::Journal,
        None,
        query.as_deref(),
    ) {
        return response;
    }
    let scope = match scope_of(&headers) {
        Ok(scope) => scope,
        Err(response) => return *response,
    };
    answer(book::list_entries(
        graph.as_ref(),
        &scope,
        &query_object(query.as_deref()),
    ))
}

async fn get_entry(
    State(graph): GraphState,
    headers: HeaderMap,
    Path(entry_id): Path<String>,
    mode: LedgerReadMode,
) -> Response {
    if let Some(response) = crate::journal_read::protected_response(
        &graph,
        &headers,
        mode,
        LedgerResource::Journal,
        Some(&entry_id),
        None,
    ) {
        return response;
    }
    let scope = match scope_of(&headers) {
        Ok(scope) => scope,
        Err(response) => return *response,
    };
    answer(book::get_entry(graph.as_ref(), &scope, &entry_id))
}

async fn update_entry(
    State(graph): GraphState,
    headers: HeaderMap,
    Path(entry_id): Path<String>,
    payload: Option<Json<Value>>,
) -> Response {
    let scope = match scope_of(&headers) {
        Ok(scope) => scope,
        Err(response) => return *response,
    };
    answer(book::update_entry(
        graph.as_ref(),
        &scope,
        &entry_id,
        &body_of(payload),
    ))
}

async fn delete_entry(
    State(graph): GraphState,
    headers: HeaderMap,
    Path(entry_id): Path<String>,
) -> Response {
    let scope = match scope_of(&headers) {
        Ok(scope) => scope,
        Err(response) => return *response,
    };
    answer(book::delete_entry(graph.as_ref(), &scope, &entry_id))
}

/// `POST /journal-entries/{id}/post`: the note becomes the posting it describes.
async fn post_draft(
    State(graph): GraphState,
    headers: HeaderMap,
    Path(entry_id): Path<String>,
) -> Response {
    let scope = match scope_of(&headers) {
        Ok(scope) => scope,
        Err(response) => return *response,
    };
    answer(book::post_draft(graph.as_ref(), &scope, &entry_id))
}

/// `POST /journal-entries/{id}/reverse`: the correcting entry for one already posted.
///
/// The date the correction carries can be given as `entry_date`; left out, the correction falls on the original's date
/// rather than on whatever day the server believes it is.
async fn reverse_entry(
    State(graph): GraphState,
    mode: Option<axum::Extension<crate::journal_trust::JournalMode>>,
    headers: HeaderMap,
    Path(entry_id): Path<String>,
    payload: Option<Json<Value>>,
) -> Response {
    use crate::journal_trust::{self, JournalMode};
    let book_id = match journal_trust::requested_book(&headers) {
        Ok(book_id) => book_id,
        Err(error) => return answer(Err(error)),
    };
    let mode = mode
        .map(|axum::Extension(mode)| Ok(mode))
        .unwrap_or_else(|| journal_trust::mode(graph.as_ref(), book_id));
    match mode {
        Ok(JournalMode::Legacy) => {
            let scope = match scope_of(&headers) {
                Ok(scope) => scope,
                Err(response) => return *response,
            };
            let corrected = payload
                .as_ref()
                .and_then(|Json(body)| body.get("entry_date"))
                .and_then(Value::as_str);
            answer(book::reverse_entry(
                graph.as_ref(),
                &scope,
                &entry_id,
                corrected,
            ))
        }
        Ok(JournalMode::Protected(trust)) => {
            let (context, key) =
                match crate::journal_workflow::trusted_journal_admission(&graph, &headers, book_id)
                {
                    Ok(admission) => admission,
                    Err(response) => return *response,
                };
            answer((|| {
                let authority = trust.load(graph.as_ref(), &context)?;
                let payload = body_of(payload);
                let fields = payload
                    .as_object()
                    .filter(|fields| fields.keys().all(|key| key == "entry_date"))
                    .ok_or_else(|| {
                        store::read::refused("journal reversal only accepts an optional entry_date")
                    })?;
                let corrected = fields
                    .get("entry_date")
                    .map(|date| {
                        date.as_str()
                            .map(str::trim)
                            .filter(|date| !date.is_empty())
                            .ok_or_else(|| {
                                store::read::refused("journal reversal entry_date must be a date")
                            })
                    })
                    .transpose()?;
                security_services::ledger_security::verification::require_reversal_lookup(
                    &context, &authority,
                )?;
                let reversal = book::prepare_protected_reversal(
                    graph.as_ref(),
                    context.scope(),
                    &entry_id,
                    corrected,
                )?;
                let guard =
                    security_services::ledger_security::reversal_requirements::authorise_reversal(
                        &context,
                        &authority,
                        reversal.target(),
                        reversal.posting(),
                        reversal.debit_total(),
                        trust.evaluation_budget,
                        key,
                    )?;
                book::commit_protected_reversal(graph.as_ref(), context.scope(), &reversal, &guard)
            })())
        }
        Err(error) => answer(Err(error)),
    }
}

async fn integrity(
    State(graph): GraphState,
    headers: HeaderMap,
    mode: LedgerReadMode,
    RawQuery(query): RawQuery,
) -> Response {
    if let Some(response) =
        crate::journal_read::integrity_response(&graph, &headers, mode, query.as_deref())
    {
        return response;
    }
    let scope = match scope_of(&headers) {
        Ok(scope) => scope,
        Err(response) => return *response,
    };
    answer(book::verify_chain(graph.as_ref(), &scope))
}

async fn checkpoint_candidate(
    State(graph): GraphState,
    headers: HeaderMap,
    mode: LedgerReadMode,
    RawQuery(query): RawQuery,
) -> Response {
    crate::journal_read::checkpoint_candidate_response(&graph, &headers, mode, query.as_deref())
}

async fn recovery_readiness(
    State(graph): GraphState,
    headers: HeaderMap,
    mode: LedgerReadMode,
    RawQuery(query): RawQuery,
) -> Response {
    crate::journal_read::recovery_readiness_response(&graph, &headers, mode, query.as_deref())
}

/// `GET /accounting/tax/`: what the Book's tax account collected, what it can reclaim, and what is owed.
///
/// The figures are the ledger's own: the tax posted with each document, added over the period. A Book whose chart holds
/// no tax account answers with nothing collected and says so, rather than implying a nil return.
async fn tax_due(
    State(graph): GraphState,
    headers: HeaderMap,
    RawQuery(query): RawQuery,
) -> Response {
    let scope = match scope_of(&headers) {
        Ok(scope) => scope,
        Err(response) => return *response,
    };
    answer(tax::tax_due(
        graph.as_ref(),
        &scope,
        &query_object(query.as_deref()),
    ))
}

/// `GET /accounting/tax-ledger/`: each tax's own account, with its opening balance, what moved it and what it comes to.
///
/// The summary above answers what is owed over a period. This is the account behind it: one row per tax, with every
/// movement kept so a figure can be followed to the entry that made it.
async fn tax_ledger(
    State(graph): GraphState,
    headers: HeaderMap,
    RawQuery(query): RawQuery,
) -> Response {
    let scope = match scope_of(&headers) {
        Ok(scope) => scope,
        Err(response) => return *response,
    };
    answer(tax_ledger_service::tax_ledger(
        graph.as_ref(),
        &scope,
        &query_object(query.as_deref()),
    ))
}

/// `GET /accounting/progress/`: how the business is doing, to any day.
///
/// The month is how figures are locked, not how they are seen, so this answers over any window that ends wherever the
/// person is standing. Nothing here is annualised or projected, and what has not been posted is counted rather than
/// hidden, because a profit that leaves those out is a profit somebody acts on.
async fn progress(
    State(graph): GraphState,
    headers: HeaderMap,
    RawQuery(query): RawQuery,
) -> Response {
    let scope = match scope_of(&headers) {
        Ok(scope) => scope,
        Err(response) => return *response,
    };
    answer(progress_service::progress(
        graph.as_ref(),
        &scope,
        &query_object(query.as_deref()),
    ))
}

/// `POST /accounting/tax-ledger/settle/`: pay a tax over, so the liability leaves the books with the money.
async fn settle_tax(
    State(graph): GraphState,
    headers: HeaderMap,
    payload: Option<Json<Value>>,
) -> Response {
    let scope = match scope_of(&headers) {
        Ok(scope) => scope,
        Err(response) => return *response,
    };
    answer(tax_ledger_service::settle_tax(
        graph.as_ref(),
        &scope,
        &body_of(payload),
    ))
}

/// `GET /accounting/taxes/`: the taxes this Book has defined, and which of them hold on a given day.
async fn list_taxes(
    State(graph): GraphState,
    headers: HeaderMap,
    RawQuery(query): RawQuery,
) -> Response {
    let scope = match scope_of(&headers) {
        Ok(scope) => scope,
        Err(response) => return *response,
    };
    answer(taxes::list_taxes(
        graph.as_ref(),
        &scope,
        &query_object(query.as_deref()),
    ))
}

/// `POST /accounting/taxes/`: define a tax, or change one that has not been used yet.
async fn save_tax(
    State(graph): GraphState,
    headers: HeaderMap,
    payload: Option<Json<Value>>,
) -> Response {
    let scope = match scope_of(&headers) {
        Ok(scope) => scope,
        Err(response) => return *response,
    };
    answer(taxes::save_tax(graph.as_ref(), &scope, &body_of(payload)))
}

/// `POST /accounting/taxes/compute/`: what each tax on a document would be, in order, before anything is posted.
async fn compute_tax(
    State(graph): GraphState,
    headers: HeaderMap,
    payload: Option<Json<Value>>,
) -> Response {
    let scope = match scope_of(&headers) {
        Ok(scope) => scope,
        Err(response) => return *response,
    };
    answer(taxes::compute_tax(
        graph.as_ref(),
        &scope,
        &body_of(payload),
    ))
}

/// `POST /accounting/taxes/retire/`: stop a tax applying from a day, keeping what it already posted.
async fn retire_tax(
    State(graph): GraphState,
    headers: HeaderMap,
    payload: Option<Json<Value>>,
) -> Response {
    let scope = match scope_of(&headers) {
        Ok(scope) => scope,
        Err(response) => return *response,
    };
    answer(taxes::retire_tax(graph.as_ref(), &scope, &body_of(payload)))
}

/// `POST /accounting/taxes/seed/`: the usual taxes, posted to the accounts this Book already has.
async fn seed_taxes(
    State(graph): GraphState,
    headers: HeaderMap,
    payload: Option<Json<Value>>,
) -> Response {
    let scope = match scope_of(&headers) {
        Ok(scope) => scope,
        Err(response) => return *response,
    };
    answer(taxes::seed_taxes(graph.as_ref(), &scope, &body_of(payload)))
}

/// `GET /accounting/vendor-bills/`: the bills received, and what each still owes when raised in another money.
async fn list_vendor_bills(
    State(graph): GraphState,
    headers: HeaderMap,
    RawQuery(query): RawQuery,
) -> Response {
    let scope = match scope_of(&headers) {
        Ok(scope) => scope,
        Err(response) => return *response,
    };
    answer(journals::list_vendor_bills(
        graph.as_ref(),
        &scope,
        &query_object(query.as_deref()),
    ))
}

/// `GET /accounting/book-currency`: the money the Book keeps, and every change of it.
async fn book_money(State(graph): GraphState, headers: HeaderMap) -> Response {
    let scope = match scope_of(&headers) {
        Ok(scope) => scope,
        Err(response) => return *response,
    };
    answer(functional_currency::book_money(graph.as_ref(), &scope))
}

/// `GET /accounting/financial-year`: the financial year a day is in, with the years beside it.
async fn financial_year(
    State(graph): GraphState,
    headers: HeaderMap,
    RawQuery(query): RawQuery,
) -> Response {
    let scope = match scope_of(&headers) {
        Ok(scope) => scope,
        Err(response) => return *response,
    };
    let today = match crate::book_day(graph.as_ref(), &scope) {
        Ok(today) => today,
        Err(error) => return answer(Err(error)),
    };
    answer(fiscal_year::financial_year(
        graph.as_ref(),
        &scope,
        &query_object(query.as_deref()),
        &today,
    ))
}

/// `POST /accounting/financial-year`: start the financial years in another month.
async fn change_financial_year(
    State(graph): GraphState,
    headers: HeaderMap,
    payload: Option<Json<Value>>,
) -> Response {
    let scope = match scope_of(&headers) {
        Ok(scope) => scope,
        Err(response) => return *response,
    };
    let today = match crate::book_day(graph.as_ref(), &scope) {
        Ok(today) => today,
        Err(error) => return answer(Err(error)),
    };
    answer(fiscal_year::change_financial_year(
        graph.as_ref(),
        &scope,
        &body_of(payload),
        &today,
    ))
}

/// `GET /accounting/working-days`: the week a business works and its holidays of a year.
async fn read_working_days(
    State(graph): GraphState,
    RawQuery(query): RawQuery,
    headers: HeaderMap,
) -> Response {
    let scope = match scope_of(&headers) {
        Ok(scope) => scope,
        Err(response) => return *response,
    };
    let today = match crate::book_day(graph.as_ref(), &scope) {
        Ok(today) => today,
        Err(error) => return answer(Err(error)),
    };
    answer(working_days::calendar(
        graph.as_ref(),
        &scope,
        &query_object(query.as_deref()),
        &today,
    ))
}

/// `GET /accounting/working-days/day`: whether a day is a working day, and the working days beside it.
async fn read_working_day(
    State(graph): GraphState,
    RawQuery(query): RawQuery,
    headers: HeaderMap,
) -> Response {
    let scope = match scope_of(&headers) {
        Ok(scope) => scope,
        Err(response) => return *response,
    };
    let today = match crate::book_day(graph.as_ref(), &scope) {
        Ok(today) => today,
        Err(error) => return answer(Err(error)),
    };
    answer(working_days::day(
        graph.as_ref(),
        &scope,
        &query_object(query.as_deref()),
        &today,
    ))
}

/// `POST /accounting/working-days`: the days of the week the business works.
async fn change_working_week(
    State(graph): GraphState,
    headers: HeaderMap,
    payload: Option<Json<Value>>,
) -> Response {
    let scope = match scope_of(&headers) {
        Ok(scope) => scope,
        Err(response) => return *response,
    };
    let today = match crate::book_day(graph.as_ref(), &scope) {
        Ok(today) => today,
        Err(error) => return answer(Err(error)),
    };
    answer(working_days::change_week(
        graph.as_ref(),
        &scope,
        &body_of(payload),
        &today,
    ))
}

/// `POST /accounting/working-days/holidays`: one more holiday.
async fn add_holiday(
    State(graph): GraphState,
    headers: HeaderMap,
    payload: Option<Json<Value>>,
) -> Response {
    let scope = match scope_of(&headers) {
        Ok(scope) => scope,
        Err(response) => return *response,
    };
    let today = match crate::book_day(graph.as_ref(), &scope) {
        Ok(today) => today,
        Err(error) => return answer(Err(error)),
    };
    answer(working_days::add_holiday(
        graph.as_ref(),
        &scope,
        &body_of(payload),
        &today,
    ))
}

/// `POST /accounting/working-days/open-days`: a day the business opens although it would be closed.
async fn add_open_day(
    State(graph): GraphState,
    headers: HeaderMap,
    payload: Option<Json<Value>>,
) -> Response {
    let scope = match scope_of(&headers) {
        Ok(scope) => scope,
        Err(response) => return *response,
    };
    let today = match crate::book_day(graph.as_ref(), &scope) {
        Ok(today) => today,
        Err(error) => return answer(Err(error)),
    };
    answer(working_days::add_open_day(
        graph.as_ref(),
        &scope,
        &body_of(payload),
        &today,
    ))
}

/// `DELETE /accounting/working-days/{id}`: what was written down by mistake.
async fn remove_from_working_days(
    State(graph): GraphState,
    Path(id): Path<String>,
    headers: HeaderMap,
) -> Response {
    let scope = match scope_of(&headers) {
        Ok(scope) => scope,
        Err(response) => return *response,
    };
    let today = match crate::book_day(graph.as_ref(), &scope) {
        Ok(today) => today,
        Err(error) => return answer(Err(error)),
    };
    answer(working_days::remove(graph.as_ref(), &scope, &id, &today))
}

/// The day it is for the Book, and this moment as text, for the places the Book is in.
fn book_today(
    graph: &(impl store::Graph + ?Sized),
    scope: &store::BookScope,
) -> Result<(common::temporal::CivilDate, String), store::StoreError> {
    let now = crate::moment_now()?;
    Ok((time_zone::day_at(graph, scope, now)?, now.to_string()))
}

/// `GET /accounting/jurisdiction`: the places the Book is in on a day, what holds each, and the Book's own taxes that hold that day.
async fn read_places(
    State(graph): GraphState,
    headers: HeaderMap,
    RawQuery(query): RawQuery,
) -> Response {
    let scope = match scope_of(&headers) {
        Ok(scope) => scope,
        Err(response) => return *response,
    };
    let asked = query_object(query.as_deref());
    let answered = book_today(graph.as_ref(), &scope).and_then(|(today, _)| {
        let mut found = places::read(graph.as_ref(), &scope, &asked, today)?;
        let day = found["date"].clone();
        let taxes = taxes::list_taxes(graph.as_ref(), &scope, &json!({"date": day}))?;
        let in_force: Vec<Value> = taxes["taxes"]
            .as_array()
            .into_iter()
            .flatten()
            .filter(|tax| tax["in_force"] == json!(true))
            .cloned()
            .collect();
        found["taxes_in_force"] = json!(in_force);
        Ok(found)
    });
    answer(answered)
}

/// `POST /accounting/jurisdiction`: the Book is in a place for a reason, such as where it is incorporated.
async fn state_place(
    State(graph): GraphState,
    headers: HeaderMap,
    payload: Option<Json<Value>>,
) -> Response {
    let scope = match scope_of(&headers) {
        Ok(scope) => scope,
        Err(response) => return *response,
    };
    let body = body_of(payload);
    answer(
        book_today(graph.as_ref(), &scope)
            .and_then(|(today, now)| places::state(graph.as_ref(), &scope, &body, today, &now)),
    )
}

/// `POST /accounting/jurisdiction/{id}/end`: the Book is no longer in the place from a day on.
async fn end_place(
    State(graph): GraphState,
    Path(id): Path<String>,
    headers: HeaderMap,
    payload: Option<Json<Value>>,
) -> Response {
    let scope = match scope_of(&headers) {
        Ok(scope) => scope,
        Err(response) => return *response,
    };
    let body = body_of(payload);
    answer(
        crate::moment_now()
            .and_then(|now| places::end(graph.as_ref(), &scope, &id, &body, &now.to_string())),
    )
}

/// `DELETE /accounting/jurisdiction/{id}`: a place named by mistake.
async fn remove_place(
    State(graph): GraphState,
    Path(id): Path<String>,
    headers: HeaderMap,
) -> Response {
    let scope = match scope_of(&headers) {
        Ok(scope) => scope,
        Err(response) => return *response,
    };
    answer(
        crate::moment_now()
            .and_then(|now| places::take_away(graph.as_ref(), &scope, &id, &now.to_string())),
    )
}

/// `GET /accounting/jurisdictions`: every country and territory on a day, with its letters and its name then.
async fn list_places(
    State(graph): GraphState,
    headers: HeaderMap,
    RawQuery(query): RawQuery,
) -> Response {
    let scope = match scope_of(&headers) {
        Ok(scope) => scope,
        Err(response) => return *response,
    };
    let asked = query_object(query.as_deref());
    answer(
        book_today(graph.as_ref(), &scope)
            .and_then(|(today, _)| places::every_place(&asked, today)),
    )
}

/// `GET /accounting/account-groups`: the Book's groups of accounts on a day, each with its accounts and the totals of
/// everything in it or under it, and the accounts in no group.
async fn read_account_groups(
    State(graph): GraphState,
    headers: HeaderMap,
    RawQuery(query): RawQuery,
) -> Response {
    let scope = match scope_of(&headers) {
        Ok(scope) => scope,
        Err(response) => return *response,
    };
    let asked = query_object(query.as_deref());
    answer(
        book_today(graph.as_ref(), &scope)
            .and_then(|(today, _)| account_groups::totals(graph.as_ref(), &scope, &asked, today)),
    )
}

/// `POST /accounting/account-groups`: a new group from a day, under another group when one is named.
async fn make_account_group(
    State(graph): GraphState,
    headers: HeaderMap,
    payload: Option<Json<Value>>,
) -> Response {
    let scope = match scope_of(&headers) {
        Ok(scope) => scope,
        Err(response) => return *response,
    };
    let body = body_of(payload);
    answer(book_today(graph.as_ref(), &scope).and_then(|(today, now)| {
        account_groups::make_group(graph.as_ref(), &scope, &body, today, &now)
    }))
}

/// `POST /accounting/account-groups/change`: from a day, a group has a new code, name or place above it.
async fn change_account_group(
    State(graph): GraphState,
    headers: HeaderMap,
    payload: Option<Json<Value>>,
) -> Response {
    let scope = match scope_of(&headers) {
        Ok(scope) => scope,
        Err(response) => return *response,
    };
    let body = body_of(payload);
    answer(book_today(graph.as_ref(), &scope).and_then(|(today, now)| {
        account_groups::change_group(graph.as_ref(), &scope, &body, today, &now)
    }))
}

/// `POST /accounting/account-groups/place`: from a day, an account is in a group, or in none.
async fn place_in_account_group(
    State(graph): GraphState,
    headers: HeaderMap,
    payload: Option<Json<Value>>,
) -> Response {
    let scope = match scope_of(&headers) {
        Ok(scope) => scope,
        Err(response) => return *response,
    };
    let body = body_of(payload);
    answer(book_today(graph.as_ref(), &scope).and_then(|(today, now)| {
        account_groups::place_account(graph.as_ref(), &scope, &body, today, &now)
    }))
}

/// `DELETE /accounting/account-groups/{key}`: a group made by mistake, once nothing is in it.
async fn remove_account_group(
    State(graph): GraphState,
    Path(key): Path<String>,
    headers: HeaderMap,
) -> Response {
    let scope = match scope_of(&headers) {
        Ok(scope) => scope,
        Err(response) => return *response,
    };
    answer(
        crate::moment_now()
            .and_then(|now| account_groups::remove(graph.as_ref(), &scope, &key, &now.to_string())),
    )
}

/// A report with the accounting standard and edition it is prepared under on its last day, or a note that the Book named none.
fn with_standard(
    graph: &(impl store::Graph + ?Sized),
    scope: &store::BookScope,
    mut report: Value,
    asked: &Value,
    day_key: &str,
) -> Result<Value, store::StoreError> {
    let written = asked
        .get(day_key)
        .and_then(Value::as_str)
        .unwrap_or_default();
    // the app sends a day with a time, such as 2026-12-31T00:00:00.000; the report is of that day
    let day = common::temporal::read_date(written.trim().split('T').next().unwrap_or_default())
        .map_err(|_| store::read::refused(&format!("{day_key} reads like 2026-12-28.")))?;
    report["prepared_under"] = reporting_standard::prepared_under(graph, scope, day)?;
    Ok(report)
}

/// `GET /accounting/reporting-standard`: the standard a report on a day is prepared under, and the standards to choose from.
async fn read_reporting_standard(
    State(graph): GraphState,
    headers: HeaderMap,
    RawQuery(query): RawQuery,
) -> Response {
    let scope = match scope_of(&headers) {
        Ok(scope) => scope,
        Err(response) => return *response,
    };
    let asked = query_object(query.as_deref());
    answer(
        book_today(graph.as_ref(), &scope)
            .and_then(|(today, _)| reporting_standard::read(graph.as_ref(), &scope, &asked, today)),
    )
}

/// `POST /accounting/reporting-standard`: from a day, the Book reports under a standard, or under its own basis.
async fn state_reporting_standard(
    State(graph): GraphState,
    headers: HeaderMap,
    payload: Option<Json<Value>>,
) -> Response {
    let scope = match scope_of(&headers) {
        Ok(scope) => scope,
        Err(response) => return *response,
    };
    let body = body_of(payload);
    answer(book_today(graph.as_ref(), &scope).and_then(|(today, now)| {
        reporting_standard::state(graph.as_ref(), &scope, &body, today, &now)
    }))
}

/// `GET /accounting/sale-terms`: every sale paid over time, or with `number` one sale's terms on `date` as known on `known_on`, and
/// what falls due when.
async fn read_sale_terms(
    State(graph): GraphState,
    headers: HeaderMap,
    RawQuery(query): RawQuery,
) -> Response {
    let scope = match scope_of(&headers) {
        Ok(scope) => scope,
        Err(response) => return *response,
    };
    let asked = query_object(query.as_deref());
    answer(
        book_today(graph.as_ref(), &scope)
            .and_then(|(today, _)| sale_terms::read(graph.as_ref(), &scope, &asked, today)),
    )
}

/// `POST /accounting/sale-terms`: the terms of a sale paid over several months, or a revision of them from a day.
async fn state_sale_terms(
    State(graph): GraphState,
    headers: HeaderMap,
    payload: Option<Json<Value>>,
) -> Response {
    let scope = match scope_of(&headers) {
        Ok(scope) => scope,
        Err(response) => return *response,
    };
    let body = body_of(payload);
    answer(
        book_today(graph.as_ref(), &scope)
            .and_then(|(today, now)| sale_terms::state(graph.as_ref(), &scope, &body, today, &now)),
    )
}

/// `GET /accounting/economic-events`: what happened, as known on `known_on`, before anything is posted.
async fn read_economic_events(
    State(graph): GraphState,
    headers: HeaderMap,
    RawQuery(query): RawQuery,
) -> Response {
    let scope = match scope_of(&headers) {
        Ok(scope) => scope,
        Err(response) => return *response,
    };
    let asked = query_object(query.as_deref());
    answer(
        book_today(graph.as_ref(), &scope)
            .and_then(|(today, _)| economic_events::read(graph.as_ref(), &scope, &asked, today)),
    )
}

/// `POST /accounting/economic-events`: writes down something that happened, such as goods delivered, without posting it.
async fn record_economic_event(
    State(graph): GraphState,
    headers: HeaderMap,
    payload: Option<Json<Value>>,
) -> Response {
    let scope = match scope_of(&headers) {
        Ok(scope) => scope,
        Err(response) => return *response,
    };
    let body = body_of(payload);
    answer(book_today(graph.as_ref(), &scope).and_then(|(today, now)| {
        economic_events::record(graph.as_ref(), &scope, &body, today, &now)
    }))
}

/// `GET /accounting/time-zone`: the clock of the Book, with the date and time on it.
async fn read_time_zone(State(graph): GraphState, headers: HeaderMap) -> Response {
    let scope = match scope_of(&headers) {
        Ok(scope) => scope,
        Err(response) => return *response,
    };
    answer(crate::moment_now().and_then(|now| time_zone::read(graph.as_ref(), &scope, now)))
}

/// `POST /accounting/time-zone`: the Book keeps another clock from now on.
async fn change_time_zone(
    State(graph): GraphState,
    headers: HeaderMap,
    payload: Option<Json<Value>>,
) -> Response {
    let scope = match scope_of(&headers) {
        Ok(scope) => scope,
        Err(response) => return *response,
    };
    let body = body_of(payload);
    answer(
        crate::moment_now().and_then(|now| time_zone::change(graph.as_ref(), &scope, &body, now)),
    )
}

/// `GET /accounting/time-zones`: every time zone, with its date and time now.
async fn list_time_zones(headers: HeaderMap) -> Response {
    if let Err(response) = scope_of(&headers) {
        return *response;
    }
    answer(crate::moment_now().and_then(time_zone::all))
}

/// `GET /accounting/calendars`: the other calendars, with their months.
async fn list_calendars(headers: HeaderMap) -> Response {
    if let Err(response) = scope_of(&headers) {
        return *response;
    }
    answer(Ok(other_calendars::list()))
}

/// `GET /accounting/calendars/day`: one day in every calendar, or the day that another calendar calls so.
async fn day_in_calendars(
    State(graph): GraphState,
    headers: HeaderMap,
    RawQuery(query): RawQuery,
) -> Response {
    let scope = match scope_of(&headers) {
        Ok(scope) => scope,
        Err(response) => return *response,
    };
    let asked = query_object(query.as_deref());
    answer(
        crate::book_day(graph.as_ref(), &scope)
            .and_then(|today| other_calendars::day(&asked, &today)),
    )
}

/// `GET /accounting/repeating-entries`: what comes back by itself, when it comes next, and what waits.
async fn list_repeating(State(graph): GraphState, headers: HeaderMap) -> Response {
    let scope = match scope_of(&headers) {
        Ok(scope) => scope,
        Err(response) => return *response,
    };
    let today = match crate::book_day(graph.as_ref(), &scope) {
        Ok(today) => today,
        Err(error) => return answer(Err(error)),
    };
    answer(repeating_entries::list(graph.as_ref(), &scope, &today))
}

/// `POST /accounting/repeating-entries`: write one down. The first one gives the Book the rule that posts them every day.
async fn create_repeating(
    State(graph): GraphState,
    headers: HeaderMap,
    payload: Option<Json<Value>>,
) -> Response {
    let scope = match scope_of(&headers) {
        Ok(scope) => scope,
        Err(response) => return *response,
    };
    answer(may_repeat_entries(graph.as_ref(), &scope).and_then(|()| {
        let kept = repeating_entries::create(
            graph.as_ref(),
            &scope,
            &body_of(payload),
            &crate::book_day(graph.as_ref(), &scope)?,
        )?;
        automation_hands::standard::install_repeating_rule(graph.as_ref(), &scope, moment())?;
        Ok(kept)
    }))
}

/// A protected journal takes an entry only with the approval of a person, which a clock cannot give.
fn may_repeat_entries(
    graph: &(impl store::Graph + ?Sized),
    scope: &store::BookScope,
) -> Result<(), store::StoreError> {
    match crate::journal_trust::mode(graph, &scope.book_id)? {
        crate::journal_trust::JournalMode::Legacy => Ok(()),
        crate::journal_trust::JournalMode::Protected(_) => Err(store::StoreError::BadRequest(
            "A Book with a protected journal cannot have entries that repeat by themselves yet."
                .into(),
        )),
    }
}

/// `POST /accounting/repeating-entries/post`: post everything that is due now.
async fn post_repeating(State(graph): GraphState, headers: HeaderMap) -> Response {
    let scope = match scope_of(&headers) {
        Ok(scope) => scope,
        Err(response) => return *response,
    };
    answer(may_repeat_entries(graph.as_ref(), &scope).and_then(|()| {
        repeating_entries::post_due(
            graph.as_ref(),
            &scope,
            &crate::book_day(graph.as_ref(), &scope)?,
            &common::dates::written_at(moment()),
        )
    }))
}

/// `POST /accounting/repeating-entries/{id}/skip`: leave out the one of a date.
async fn skip_repeating(
    State(graph): GraphState,
    Path(id): Path<String>,
    headers: HeaderMap,
    payload: Option<Json<Value>>,
) -> Response {
    let scope = match scope_of(&headers) {
        Ok(scope) => scope,
        Err(response) => return *response,
    };
    answer(repeating_entries::skip(
        graph.as_ref(),
        &scope,
        &id,
        &body_of(payload),
    ))
}

/// `POST /accounting/repeating-entries/{id}/stop`: no more of it is posted.
async fn stop_repeating(
    State(graph): GraphState,
    Path(id): Path<String>,
    headers: HeaderMap,
) -> Response {
    let scope = match scope_of(&headers) {
        Ok(scope) => scope,
        Err(response) => return *response,
    };
    let today = match crate::book_day(graph.as_ref(), &scope) {
        Ok(today) => today,
        Err(error) => return answer(Err(error)),
    };
    answer(repeating_entries::stop(graph.as_ref(), &scope, &id, &today))
}

/// `POST /accounting/book-currency`: keep the Book in another money from now on. What was recorded stays as it was.
async fn change_book_money(
    State(graph): GraphState,
    headers: HeaderMap,
    payload: Option<Json<Value>>,
) -> Response {
    let scope = match scope_of(&headers) {
        Ok(scope) => scope,
        Err(response) => return *response,
    };
    let mut body = body_of(payload);
    // the day is the engine's: a change counts from when it is made
    let changed = may_change_its_money(graph.as_ref(), &scope)
        .and_then(|()| crate::book_day(graph.as_ref(), &scope))
        .map(|today| body["changed_at"] = json!(today))
        .and_then(|()| functional_currency::change_book_money(graph.as_ref(), &scope, &body));
    answer(changed)
}

/// The reports of a protected Book are worked out from its sealed journal, and they do not read the changes yet.
pub(crate) fn may_change_its_money(
    graph: &(impl store::Graph + ?Sized),
    scope: &store::BookScope,
) -> Result<(), store::StoreError> {
    match crate::journal_trust::mode(graph, &scope.book_id)? {
        crate::journal_trust::JournalMode::Legacy => Ok(()),
        crate::journal_trust::JournalMode::Protected(_) => Err(store::StoreError::BadRequest(
            "A Book with a protected journal cannot change its currency yet.".into(),
        )),
    }
}

/// `POST /accounting/fx-difference/`: the difference the rate made on a payment, posted on its own.
async fn fx_difference(
    State(graph): GraphState,
    headers: HeaderMap,
    payload: Option<Json<Value>>,
) -> Response {
    let scope = match scope_of(&headers) {
        Ok(scope) => scope,
        Err(response) => return *response,
    };
    answer(fx_settlement::settle_difference(
        graph.as_ref(),
        &scope,
        &body_of(payload),
    ))
}

/// `GET /accounting/fx-balances/`: the documents this Book holds in another money, by currency.
async fn fx_balances(State(graph): GraphState, headers: HeaderMap) -> Response {
    let scope = match scope_of(&headers) {
        Ok(scope) => scope,
        Err(response) => return *response,
    };
    answer(accounting::fx_balances::fx_balances(graph.as_ref(), &scope))
}

/// `GET /accounting/exchange-differences/`: what the rate did over a period, settled and unsettled told apart.
async fn exchange_differences(
    State(graph): GraphState,
    headers: HeaderMap,
    RawQuery(query): RawQuery,
) -> Response {
    let scope = match scope_of(&headers) {
        Ok(scope) => scope,
        Err(response) => return *response,
    };
    answer(accounting::exchange::exchange_differences(
        graph.as_ref(),
        &scope,
        &query_object(query.as_deref()),
    ))
}

/// `POST /accounting/fx-settlement`: record that a foreign debt was paid, and what the rate did to it.
async fn settle_foreign(
    State(graph): GraphState,
    headers: HeaderMap,
    payload: Option<Json<Value>>,
) -> Response {
    let scope = match scope_of(&headers) {
        Ok(scope) => scope,
        Err(response) => return *response,
    };
    answer(fx_settlement::settle_foreign(
        graph.as_ref(),
        &scope,
        &body_of(payload),
    ))
}

/// `POST /accounting/fx-revaluation`: restate foreign balances at a closing rate and post what the rate did.
async fn revalue_foreign(
    State(graph): GraphState,
    headers: HeaderMap,
    payload: Option<Json<Value>>,
) -> Response {
    let scope = match scope_of(&headers) {
        Ok(scope) => scope,
        Err(response) => return *response,
    };
    answer(fx_revaluation::revalue(
        graph.as_ref(),
        &scope,
        &body_of(payload),
    ))
}

/// `POST /accounting/closed-periods/`: lock a month so nothing more can be posted into it.
async fn close_period(
    State(graph): GraphState,
    mode: Option<axum::Extension<crate::journal_trust::JournalMode>>,
    headers: HeaderMap,
    Json(payload): Json<Value>,
) -> Response {
    change_period(
        graph,
        mode,
        headers,
        payload,
        store::protected_period::PeriodOperation::Close,
    )
}

fn change_period(
    graph: GraphHandle,
    mode: Option<axum::Extension<crate::journal_trust::JournalMode>>,
    headers: HeaderMap,
    payload: Value,
    operation: store::protected_period::PeriodOperation,
) -> Response {
    use crate::journal_trust::{self, JournalMode};
    use store::protected_period::PeriodOperation;

    let book_id = match journal_trust::requested_book(&headers) {
        Ok(book_id) => book_id,
        Err(error) => return answer(Err(error)),
    };
    let mode = mode
        .map(|axum::Extension(mode)| Ok(mode))
        .unwrap_or_else(|| journal_trust::mode(graph.as_ref(), book_id));
    match mode {
        Ok(JournalMode::Legacy) => {
            let scope = match scope_of(&headers) {
                Ok(scope) => scope,
                Err(response) => return *response,
            };
            answer(match operation {
                PeriodOperation::Close => periods::close_period(graph.as_ref(), &scope, &payload),
                PeriodOperation::Reopen => periods::reopen_period(graph.as_ref(), &scope, &payload),
            })
        }
        Ok(JournalMode::Protected(trust)) => {
            let (context, key) =
                match crate::journal_workflow::trusted_journal_admission(&graph, &headers, book_id)
                {
                    Ok(admission) => admission,
                    Err(response) => return *response,
                };
            answer((|| {
                let authority = trust.load(graph.as_ref(), &context)?;
                let fields = periods::prepare_protected_change(operation, &payload)?;
                if matches!(operation, PeriodOperation::Close) {
                    periods::require_own_period(graph.as_ref(), context.scope(), &fields)?;
                }
                security_services::enforcement::integration::ledger::execute_period_change(
                    graph.as_ref(),
                    &context,
                    &authority,
                    operation,
                    &fields,
                    trust.evaluation_budget,
                    key,
                )
            })())
        }
        Err(error) => answer(Err(error)),
    }
}

/// `GET /accounting/aged-payables`: what the business owes, to whom, how late, and a sentence saying what to pay.
///
/// The mirror of the receivables ageing. Each supplier is listed with what is still owed after the money that has
/// actually gone out, split by how late it is, and one plain sentence naming the oldest unpaid bill.
async fn list_aged_payables(
    State(graph): GraphState,
    headers: HeaderMap,
    RawQuery(query): RawQuery,
) -> Response {
    let scope = match scope_of(&headers) {
        Ok(scope) => scope,
        Err(response) => return *response,
    };
    answer(aged_payables::aged_payables(
        graph.as_ref(),
        &scope,
        &query_object(query.as_deref()),
    ))
}

/// `GET /accounting/aged-receivables`: who owes the business, how late they are, and a sentence to send them.
///
/// The day to age to is the one asked for; with none asked for the newest date the Book holds is used and the answer
/// says which day it used. Each customer is listed with what they still owe after the money that actually arrived,
/// split by how late it is, and one plain sentence naming the oldest unpaid invoice.
async fn list_aged_receivables(
    State(graph): GraphState,
    headers: HeaderMap,
    RawQuery(query): RawQuery,
) -> Response {
    let scope = match scope_of(&headers) {
        Ok(scope) => scope,
        Err(response) => return *response,
    };
    answer(aged_receivables::aged_receivables(
        graph.as_ref(),
        &scope,
        &query_object(query.as_deref()),
    ))
}

/// `POST /accounting/bank-reconciliation/match`: match the statement a bank sent against what the cash book holds.
///
/// The answer names what matches, what the statement carries and the books do not, and what the books hold and the
/// statement does not, then proves that the difference between the two balances is exactly those lines.
async fn reconcile_bank(
    State(graph): GraphState,
    headers: HeaderMap,
    Json(payload): Json<Value>,
) -> Response {
    let scope = match scope_of(&headers) {
        Ok(scope) => scope,
        Err(response) => return *response,
    };
    answer(bank_reconciliation::reconcile(
        graph.as_ref(),
        &scope,
        &payload,
    ))
}

/// `GET /accounting/measures/`: what this Book measures itself by, worked out over a window.
async fn list_measures(
    State(graph): GraphState,
    headers: HeaderMap,
    RawQuery(query): RawQuery,
) -> Response {
    let scope = match scope_of(&headers) {
        Ok(scope) => scope,
        Err(response) => return *response,
    };
    answer(measures::list_measures(
        graph.as_ref(),
        &scope,
        &query_object(query.as_deref()),
    ))
}

/// `POST /accounting/measures/`: add a measure to this Book. A measure is a row, so this checks the row, not a list.
async fn create_measure(
    State(graph): GraphState,
    headers: HeaderMap,
    Json(payload): Json<Value>,
) -> Response {
    let scope = match scope_of(&headers) {
        Ok(scope) => scope,
        Err(response) => return *response,
    };
    answer(measures::create_measure(graph.as_ref(), &scope, &payload))
}

/// `POST /accounting/facts`: a person states what happened and the engine posts it.
///
/// The accounts come from the Book's own chart, matched against the words used, so nothing here names an account. A
/// refusal says what the Book holds instead, and `rehearse` answers the posting without making it.
async fn record_fact(
    State(graph): GraphState,
    headers: HeaderMap,
    Json(payload): Json<Value>,
) -> Response {
    let scope = match scope_of(&headers) {
        Ok(scope) => scope,
        Err(response) => return *response,
    };
    answer(accounting::facts::record_fact(
        graph.as_ref(),
        &scope,
        &payload,
    ))
}

/// `POST /accounting/measures/standard`: give this Book a new Book's measures.
///
/// A Book opened before these existed, or one whose measures a person took away, can ask for them back. Installing is
/// safe to repeat: a measure the Book already has by name is left exactly as the person left it.
async fn install_standard_measures(State(graph): GraphState, headers: HeaderMap) -> Response {
    let scope = match scope_of(&headers) {
        Ok(scope) => scope,
        Err(response) => return *response,
    };
    answer(measures::install_default_measures(graph.as_ref(), &scope))
}

/// `DELETE /accounting/measures/:name`: stop measuring something.
async fn delete_measure(
    State(graph): GraphState,
    headers: HeaderMap,
    Path(name): Path<String>,
) -> Response {
    let scope = match scope_of(&headers) {
        Ok(scope) => scope,
        Err(response) => return *response,
    };
    answer(measures::delete_measure(graph.as_ref(), &scope, &name))
}

/// `POST /accounting/closed-periods/reopen`: unlock a month that was closed by mistake.
async fn reopen_period(
    State(graph): GraphState,
    mode: Option<axum::Extension<crate::journal_trust::JournalMode>>,
    headers: HeaderMap,
    Json(payload): Json<Value>,
) -> Response {
    change_period(
        graph,
        mode,
        headers,
        payload,
        store::protected_period::PeriodOperation::Reopen,
    )
}

/// `GET /accounting/closed-periods/`: the months closed, and the day the open books begin.
async fn closed_periods(
    State(graph): GraphState,
    headers: HeaderMap,
    mode: LedgerReadMode,
    RawQuery(query): RawQuery,
) -> Response {
    if let Some(response) =
        crate::journal_read::closed_period_response(&graph, &headers, mode, query.as_deref())
    {
        return response;
    }
    let scope = match scope_of(&headers) {
        Ok(scope) => scope,
        Err(response) => return *response,
    };
    answer(periods::list_periods(graph.as_ref(), &scope))
}

async fn ledger(
    State(graph): GraphState,
    headers: HeaderMap,
    Path(account_number): Path<String>,
    RawQuery(query): RawQuery,
    mode: LedgerReadMode,
) -> Response {
    if let Some(response) = crate::journal_read::account_report_response(
        &graph,
        &headers,
        mode,
        book::SnapshotReport::AccountLedger,
        &account_number,
        query.as_deref(),
    ) {
        return response;
    }
    let scope = match scope_of(&headers) {
        Ok(scope) => scope,
        Err(response) => return *response,
    };
    answer(book::ledger_report(
        graph.as_ref(),
        &scope,
        &account_number,
        &query_object(query.as_deref()),
    ))
}

/// `GET /accounts/{number}/postings`: the lines that moved one account, walked to through the ledger's edges.
///
/// The limit is the caller's, with a sane cap: an account can have been moved more times than one answer should carry,
/// and paging it is the client's business, but an unpaged read must still not ask for the whole ledger.
async fn account_postings(
    State(graph): GraphState,
    headers: HeaderMap,
    Path(account_number): Path<String>,
    RawQuery(query): RawQuery,
    mode: LedgerReadMode,
) -> Response {
    if let Some(response) = crate::journal_read::account_report_response(
        &graph,
        &headers,
        mode,
        book::SnapshotReport::AccountPostings,
        &account_number,
        query.as_deref(),
    ) {
        return response;
    }
    let scope = match scope_of(&headers) {
        Ok(scope) => scope,
        Err(response) => return *response,
    };
    let asked = query_object(query.as_deref())
        .get("limit")
        .and_then(Value::as_u64)
        .unwrap_or(200);
    answer(book::account_postings(
        graph.as_ref(),
        &scope,
        &account_number,
        asked.min(5000) as usize,
    ))
}

async fn general_ledger(
    State(graph): GraphState,
    headers: HeaderMap,
    RawQuery(query): RawQuery,
    mode: LedgerReadMode,
) -> Response {
    if let Some(response) = crate::journal_read::report_response(
        &graph,
        &headers,
        mode,
        book::SnapshotReport::GeneralLedger,
        query.as_deref(),
    ) {
        return response;
    }
    let scope = match scope_of(&headers) {
        Ok(scope) => scope,
        Err(response) => return *response,
    };
    answer(book::general_ledger(
        graph.as_ref(),
        &scope,
        &query_object(query.as_deref()),
    ))
}

async fn trial_balance(
    State(graph): GraphState,
    headers: HeaderMap,
    RawQuery(query): RawQuery,
    mode: LedgerReadMode,
) -> Response {
    if let Some(response) = crate::journal_read::report_response(
        &graph,
        &headers,
        mode,
        book::SnapshotReport::TrialBalance,
        query.as_deref(),
    ) {
        return response;
    }
    let scope = match scope_of(&headers) {
        Ok(scope) => scope,
        Err(response) => return *response,
    };
    answer(book::trial_balance(
        graph.as_ref(),
        &scope,
        &query_object(query.as_deref()),
    ))
}

async fn income_statement(
    State(graph): GraphState,
    headers: HeaderMap,
    RawQuery(query): RawQuery,
    mode: LedgerReadMode,
) -> Response {
    if let Some(response) = crate::journal_read::report_response(
        &graph,
        &headers,
        mode,
        book::SnapshotReport::IncomeStatement,
        query.as_deref(),
    ) {
        return response;
    }
    let scope = match scope_of(&headers) {
        Ok(scope) => scope,
        Err(response) => return *response,
    };
    let asked = query_object(query.as_deref());
    answer(
        book::income_statement(graph.as_ref(), &scope, &asked)
            .and_then(|report| with_standard(graph.as_ref(), &scope, report, &asked, "end_date")),
    )
}

async fn cash_flow(
    State(graph): GraphState,
    headers: HeaderMap,
    RawQuery(query): RawQuery,
    mode: LedgerReadMode,
) -> Response {
    if let Some(response) = crate::journal_read::report_response(
        &graph,
        &headers,
        mode,
        book::SnapshotReport::CashFlow,
        query.as_deref(),
    ) {
        return response;
    }
    let scope = match scope_of(&headers) {
        Ok(scope) => scope,
        Err(response) => return *response,
    };
    answer(book::cash_flow(
        graph.as_ref(),
        &scope,
        &query_object(query.as_deref()),
    ))
}

async fn balance_sheet(
    State(graph): GraphState,
    headers: HeaderMap,
    RawQuery(query): RawQuery,
    mode: LedgerReadMode,
) -> Response {
    if let Some(response) = crate::journal_read::report_response(
        &graph,
        &headers,
        mode,
        book::SnapshotReport::BalanceSheet,
        query.as_deref(),
    ) {
        return response;
    }
    let scope = match scope_of(&headers) {
        Ok(scope) => scope,
        Err(response) => return *response,
    };
    let asked = query_object(query.as_deref());
    answer(
        book::balance_sheet(graph.as_ref(), &scope, &asked)
            .and_then(|report| with_standard(graph.as_ref(), &scope, report, &asked, "as_of_date")),
    )
}

async fn create_sale(
    State(graph): GraphState,
    headers: HeaderMap,
    payload: Option<Json<Value>>,
) -> Response {
    let scope = match scope_of(&headers) {
        Ok(scope) => scope,
        Err(response) => return *response,
    };
    answer(journals::create_sale(
        graph.as_ref(),
        &scope,
        &body_of(payload),
    ))
}

async fn list_sales(
    State(graph): GraphState,
    headers: HeaderMap,
    RawQuery(query): RawQuery,
) -> Response {
    let scope = match scope_of(&headers) {
        Ok(scope) => scope,
        Err(response) => return *response,
    };
    answer(journals::list_sales(
        graph.as_ref(),
        &scope,
        &query_object(query.as_deref()),
    ))
}

async fn get_sale(
    State(graph): GraphState,
    headers: HeaderMap,
    Path(entry_id): Path<String>,
) -> Response {
    let scope = match scope_of(&headers) {
        Ok(scope) => scope,
        Err(response) => return *response,
    };
    answer(journals::get_sale(graph.as_ref(), &scope, &entry_id))
}

async fn create_purchase(
    State(graph): GraphState,
    headers: HeaderMap,
    payload: Option<Json<Value>>,
) -> Response {
    let scope = match scope_of(&headers) {
        Ok(scope) => scope,
        Err(response) => return *response,
    };
    answer(journals::create_purchase(
        graph.as_ref(),
        &scope,
        &body_of(payload),
    ))
}

async fn list_purchases(
    State(graph): GraphState,
    headers: HeaderMap,
    RawQuery(query): RawQuery,
) -> Response {
    let scope = match scope_of(&headers) {
        Ok(scope) => scope,
        Err(response) => return *response,
    };
    answer(journals::list_purchases(
        graph.as_ref(),
        &scope,
        &query_object(query.as_deref()),
    ))
}

async fn create_expense(
    State(graph): GraphState,
    headers: HeaderMap,
    payload: Option<Json<Value>>,
) -> Response {
    let scope = match scope_of(&headers) {
        Ok(scope) => scope,
        Err(response) => return *response,
    };
    answer(expenses::create_expense(
        graph.as_ref(),
        &scope,
        &body_of(payload),
    ))
}

async fn list_expenses(
    State(graph): GraphState,
    headers: HeaderMap,
    RawQuery(query): RawQuery,
) -> Response {
    let scope = match scope_of(&headers) {
        Ok(scope) => scope,
        Err(response) => return *response,
    };
    answer(expenses::list_expenses(
        graph.as_ref(),
        &scope,
        &query_object(query.as_deref()),
    ))
}

async fn post_payroll(
    State(graph): GraphState,
    headers: HeaderMap,
    payload: Option<Json<Value>>,
) -> Response {
    let scope = match scope_of(&headers) {
        Ok(scope) => scope,
        Err(response) => return *response,
    };
    answer(payroll::post_run(graph.as_ref(), &scope, &body_of(payload)))
}

/// A pay run is worked out in the Book's own money.
async fn open_pay_run(
    State(graph): GraphState,
    headers: HeaderMap,
    payload: Option<Json<Value>>,
) -> Response {
    let scope = match scope_of(&headers) {
        Ok(scope) => scope,
        Err(response) => return *response,
    };
    let opened =
        accounting::document_currency::book_currency(graph.as_ref(), &scope).and_then(|currency| {
            pay_runs::open(
                graph.as_ref(),
                &scope,
                &currency,
                &body_of(payload),
                moment(),
            )
        });
    answer(opened)
}

async fn list_pay_runs(
    State(graph): GraphState,
    headers: HeaderMap,
    RawQuery(query): RawQuery,
) -> Response {
    let scope = match scope_of(&headers) {
        Ok(scope) => scope,
        Err(response) => return *response,
    };
    answer(pay_runs::runs(
        graph.as_ref(),
        &scope,
        &query_object(query.as_deref()),
    ))
}

async fn get_pay_run(
    State(graph): GraphState,
    headers: HeaderMap,
    Path(run_id): Path<String>,
) -> Response {
    let scope = match scope_of(&headers) {
        Ok(scope) => scope,
        Err(response) => return *response,
    };
    answer(pay_runs::run(graph.as_ref(), &scope, &run_id))
}

async fn change_pay_run(
    State(graph): GraphState,
    headers: HeaderMap,
    Path(run_id): Path<String>,
    payload: Option<Json<Value>>,
) -> Response {
    let scope = match scope_of(&headers) {
        Ok(scope) => scope,
        Err(response) => return *response,
    };
    answer(pay_run_moves::change(
        graph.as_ref(),
        &scope,
        &run_id,
        &body_of(payload),
        moment(),
    ))
}

async fn approve_pay_run(
    State(graph): GraphState,
    headers: HeaderMap,
    Path(run_id): Path<String>,
    payload: Option<Json<Value>>,
) -> Response {
    let scope = match scope_of(&headers) {
        Ok(scope) => scope,
        Err(response) => return *response,
    };
    let revision = text(&body_of(payload), "revision");
    answer(pay_run_moves::approve(
        graph.as_ref(),
        &scope,
        &run_id,
        &revision,
        moment(),
    ))
}

async fn cancel_pay_run(
    State(graph): GraphState,
    headers: HeaderMap,
    Path(run_id): Path<String>,
    payload: Option<Json<Value>>,
) -> Response {
    let scope = match scope_of(&headers) {
        Ok(scope) => scope,
        Err(response) => return *response,
    };
    let revision = text(&body_of(payload), "revision");
    answer(pay_run_moves::cancel(
        graph.as_ref(),
        &scope,
        &run_id,
        &revision,
        moment(),
    ))
}

async fn post_pay_run(
    State(graph): GraphState,
    headers: HeaderMap,
    Path(run_id): Path<String>,
    payload: Option<Json<Value>>,
) -> Response {
    let scope = match scope_of(&headers) {
        Ok(scope) => scope,
        Err(response) => return *response,
    };
    answer(calculation::financial::payroll::payroll_commitment::commit(
        graph.as_ref(),
        &scope,
        &run_id,
        &body_of(payload),
        moment(),
    ))
}

async fn list_payroll(
    State(graph): GraphState,
    headers: HeaderMap,
    RawQuery(query): RawQuery,
) -> Response {
    let scope = match scope_of(&headers) {
        Ok(scope) => scope,
        Err(response) => return *response,
    };
    answer(payroll::list_runs(
        graph.as_ref(),
        &scope,
        &query_object(query.as_deref()),
    ))
}

async fn find_in_the_book(
    State(graph): GraphState,
    headers: HeaderMap,
    RawQuery(query): RawQuery,
) -> Response {
    let scope = match scope_of(&headers) {
        Ok(scope) => scope,
        Err(response) => return *response,
    };
    answer(find::find(
        graph.as_ref(),
        &scope,
        &query_object(query.as_deref()),
    ))
}

async fn provide_for_doubtful_debts(
    State(graph): GraphState,
    headers: HeaderMap,
    payload: Option<Json<Value>>,
) -> Response {
    let scope = match scope_of(&headers) {
        Ok(scope) => scope,
        Err(response) => return *response,
    };
    answer(doubtful_debts::provide(
        graph.as_ref(),
        &scope,
        &body_of(payload),
    ))
}

async fn list_doubtful_debt_provisions(
    State(graph): GraphState,
    headers: HeaderMap,
    RawQuery(query): RawQuery,
) -> Response {
    let scope = match scope_of(&headers) {
        Ok(scope) => scope,
        Err(response) => return *response,
    };
    answer(doubtful_debts::list_provisions(
        graph.as_ref(),
        &scope,
        &query_object(query.as_deref()),
    ))
}

async fn close_the_year(
    State(graph): GraphState,
    headers: HeaderMap,
    payload: Option<Json<Value>>,
) -> Response {
    let scope = match scope_of(&headers) {
        Ok(scope) => scope,
        Err(response) => return *response,
    };
    answer(year_end_close::close_year(
        graph.as_ref(),
        &scope,
        &body_of(payload),
    ))
}

async fn list_closed_years(
    State(graph): GraphState,
    headers: HeaderMap,
    RawQuery(query): RawQuery,
) -> Response {
    let scope = match scope_of(&headers) {
        Ok(scope) => scope,
        Err(response) => return *response,
    };
    answer(year_end_close::list_closed_years(
        graph.as_ref(),
        &scope,
        &query_object(query.as_deref()),
    ))
}

async fn adjust_stock(
    State(graph): GraphState,
    headers: HeaderMap,
    payload: Option<Json<Value>>,
) -> Response {
    let scope = match scope_of(&headers) {
        Ok(scope) => scope,
        Err(response) => return *response,
    };
    answer(stock_adjustments::adjust(
        graph.as_ref(),
        &scope,
        &body_of(payload),
    ))
}

async fn clear_from_suspense(
    State(graph): GraphState,
    headers: HeaderMap,
    payload: Option<Json<Value>>,
) -> Response {
    let scope = match scope_of(&headers) {
        Ok(scope) => scope,
        Err(response) => return *response,
    };
    answer(accounting::suspense::clear_suspense(
        graph.as_ref(),
        &scope,
        &body_of(payload),
    ))
}

async fn list_stock_adjustments(
    State(graph): GraphState,
    headers: HeaderMap,
    RawQuery(query): RawQuery,
) -> Response {
    let scope = match scope_of(&headers) {
        Ok(scope) => scope,
        Err(response) => return *response,
    };
    answer(stock_adjustments::list_adjustments(
        graph.as_ref(),
        &scope,
        &query_object(query.as_deref()),
    ))
}

async fn write_off_bad_debt(
    State(graph): GraphState,
    headers: HeaderMap,
    payload: Option<Json<Value>>,
) -> Response {
    let scope = match scope_of(&headers) {
        Ok(scope) => scope,
        Err(response) => return *response,
    };
    answer(bad_debts::write_off(
        graph.as_ref(),
        &scope,
        &body_of(payload),
    ))
}

async fn list_bad_debts(
    State(graph): GraphState,
    headers: HeaderMap,
    RawQuery(query): RawQuery,
) -> Response {
    let scope = match scope_of(&headers) {
        Ok(scope) => scope,
        Err(response) => return *response,
    };
    answer(bad_debts::list_written_off(
        graph.as_ref(),
        &scope,
        &query_object(query.as_deref()),
    ))
}

async fn post_opening_balances(
    State(graph): GraphState,
    headers: HeaderMap,
    payload: Option<Json<Value>>,
) -> Response {
    let scope = match scope_of(&headers) {
        Ok(scope) => scope,
        Err(response) => return *response,
    };
    answer(opening_balances::post_opening_balances(
        graph.as_ref(),
        &scope,
        &body_of(payload),
    ))
}

async fn read_opening_balances(State(graph): GraphState, headers: HeaderMap) -> Response {
    let scope = match scope_of(&headers) {
        Ok(scope) => scope,
        Err(response) => return *response,
    };
    answer(opening_balances::opening_balances(graph.as_ref(), &scope))
}

async fn record_accrual(
    State(graph): GraphState,
    headers: HeaderMap,
    payload: Option<Json<Value>>,
) -> Response {
    let scope = match scope_of(&headers) {
        Ok(scope) => scope,
        Err(response) => return *response,
    };
    answer(accruals::record_accrual(
        graph.as_ref(),
        &scope,
        &body_of(payload),
    ))
}

async fn reverse_accrual(
    State(graph): GraphState,
    headers: HeaderMap,
    payload: Option<Json<Value>>,
) -> Response {
    let scope = match scope_of(&headers) {
        Ok(scope) => scope,
        Err(response) => return *response,
    };
    answer(accruals::reverse_accrual(
        graph.as_ref(),
        &scope,
        &body_of(payload),
    ))
}

async fn list_accruals(
    State(graph): GraphState,
    headers: HeaderMap,
    RawQuery(query): RawQuery,
) -> Response {
    let scope = match scope_of(&headers) {
        Ok(scope) => scope,
        Err(response) => return *response,
    };
    answer(accruals::list_accruals(
        graph.as_ref(),
        &scope,
        &query_object(query.as_deref()),
    ))
}

async fn record_prepayment(
    State(graph): GraphState,
    headers: HeaderMap,
    payload: Option<Json<Value>>,
) -> Response {
    let scope = match scope_of(&headers) {
        Ok(scope) => scope,
        Err(response) => return *response,
    };
    answer(accruals::record_prepayment(
        graph.as_ref(),
        &scope,
        &body_of(payload),
    ))
}

async fn release_prepayment(
    State(graph): GraphState,
    headers: HeaderMap,
    payload: Option<Json<Value>>,
) -> Response {
    let scope = match scope_of(&headers) {
        Ok(scope) => scope,
        Err(response) => return *response,
    };
    answer(accruals::release_prepayment(
        graph.as_ref(),
        &scope,
        &body_of(payload),
    ))
}

async fn list_prepayments(
    State(graph): GraphState,
    headers: HeaderMap,
    RawQuery(query): RawQuery,
) -> Response {
    let scope = match scope_of(&headers) {
        Ok(scope) => scope,
        Err(response) => return *response,
    };
    answer(accruals::list_prepayments(
        graph.as_ref(),
        &scope,
        &query_object(query.as_deref()),
    ))
}

async fn post_depreciation_month(
    State(graph): GraphState,
    headers: HeaderMap,
    payload: Option<Json<Value>>,
) -> Response {
    let scope = match scope_of(&headers) {
        Ok(scope) => scope,
        Err(response) => return *response,
    };
    match depreciation::post_month(graph.as_ref(), &scope, &body_of(payload)) {
        Ok(posted) => answer(Ok(posted)),
        Err(interrupted) => {
            let message = interrupted.to_string();
            let response = answer(Err(interrupted.source));
            match interrupted.progress {
                Some(progress) => {
                    let committed = progress["posted"].as_array().map_or(0, Vec::len);
                    let message = if committed == 0 {
                        message
                    } else {
                        format!("{committed} depreciation charges posted before the run stopped. {message}")
                    };
                    (
                        response.status(),
                        Json(json!({"error": message, "posting_progress": progress})),
                    )
                        .into_response()
                }
                None => response,
            }
        }
    }
}

async fn post_depreciation_entry(
    State(graph): GraphState,
    headers: HeaderMap,
    payload: Option<Json<Value>>,
) -> Response {
    let scope = match scope_of(&headers) {
        Ok(scope) => scope,
        Err(response) => return *response,
    };
    answer(depreciation::post_one(
        graph.as_ref(),
        &scope,
        &body_of(payload),
    ))
}

async fn list_depreciation_posted(
    State(graph): GraphState,
    headers: HeaderMap,
    RawQuery(query): RawQuery,
) -> Response {
    let scope = match scope_of(&headers) {
        Ok(scope) => scope,
        Err(response) => return *response,
    };
    answer(depreciation::list_posted(
        graph.as_ref(),
        &scope,
        &query_object(query.as_deref()),
    ))
}

async fn unposted_depreciation(State(graph): GraphState, headers: HeaderMap) -> Response {
    let scope = match scope_of(&headers) {
        Ok(scope) => scope,
        Err(response) => return *response,
    };
    answer(depreciation::unposted(graph.as_ref(), &scope))
}

async fn create_receipt(
    State(graph): GraphState,
    headers: HeaderMap,
    payload: Option<Json<Value>>,
) -> Response {
    let scope = match scope_of(&headers) {
        Ok(scope) => scope,
        Err(response) => return *response,
    };
    answer(journals::create_receipt(
        graph.as_ref(),
        &scope,
        &body_of(payload),
    ))
}

async fn list_receipts(
    State(graph): GraphState,
    headers: HeaderMap,
    RawQuery(query): RawQuery,
) -> Response {
    let scope = match scope_of(&headers) {
        Ok(scope) => scope,
        Err(response) => return *response,
    };
    answer(journals::list_receipts(
        graph.as_ref(),
        &scope,
        &query_object(query.as_deref()),
    ))
}

async fn create_disbursement(
    State(graph): GraphState,
    headers: HeaderMap,
    payload: Option<Json<Value>>,
) -> Response {
    let scope = match scope_of(&headers) {
        Ok(scope) => scope,
        Err(response) => return *response,
    };
    answer(journals::create_disbursement(
        graph.as_ref(),
        &scope,
        &body_of(payload),
    ))
}

async fn list_disbursements(
    State(graph): GraphState,
    headers: HeaderMap,
    RawQuery(query): RawQuery,
) -> Response {
    let scope = match scope_of(&headers) {
        Ok(scope) => scope,
        Err(response) => return *response,
    };
    answer(journals::list_disbursements(
        graph.as_ref(),
        &scope,
        &query_object(query.as_deref()),
    ))
}

async fn create_sales_return(
    State(graph): GraphState,
    headers: HeaderMap,
    payload: Option<Json<Value>>,
) -> Response {
    let scope = match scope_of(&headers) {
        Ok(scope) => scope,
        Err(response) => return *response,
    };
    answer(journals::create_sales_return(
        graph.as_ref(),
        &scope,
        &body_of(payload),
    ))
}

async fn create_purchases_return(
    State(graph): GraphState,
    headers: HeaderMap,
    payload: Option<Json<Value>>,
) -> Response {
    let scope = match scope_of(&headers) {
        Ok(scope) => scope,
        Err(response) => return *response,
    };
    answer(journals::create_purchases_return(
        graph.as_ref(),
        &scope,
        &body_of(payload),
    ))
}

async fn create_vendor_bill(
    State(graph): GraphState,
    headers: HeaderMap,
    payload: Option<Json<Value>>,
) -> Response {
    let scope = match scope_of(&headers) {
        Ok(scope) => scope,
        Err(response) => return *response,
    };
    answer(journals::create_vendor_bill(
        graph.as_ref(),
        &scope,
        &body_of(payload),
    ))
}

async fn receivables(
    State(graph): GraphState,
    headers: HeaderMap,
    RawQuery(query): RawQuery,
) -> Response {
    let scope = match scope_of(&headers) {
        Ok(scope) => scope,
        Err(response) => return *response,
    };
    answer(journals::receivables_ledger(
        graph.as_ref(),
        &scope,
        &query_object(query.as_deref()),
    ))
}

async fn payables(
    State(graph): GraphState,
    headers: HeaderMap,
    RawQuery(query): RawQuery,
) -> Response {
    let scope = match scope_of(&headers) {
        Ok(scope) => scope,
        Err(response) => return *response,
    };
    answer(journals::payables_ledger(
        graph.as_ref(),
        &scope,
        &query_object(query.as_deref()),
    ))
}

async fn fixed_asset_ledger(
    State(graph): GraphState,
    headers: HeaderMap,
    RawQuery(query): RawQuery,
) -> Response {
    let scope = match scope_of(&headers) {
        Ok(scope) => scope,
        Err(response) => return *response,
    };
    answer(journals::fixed_assets_ledger(
        graph.as_ref(),
        &scope,
        &query_object(query.as_deref()),
    ))
}

async fn inventory(
    State(graph): GraphState,
    headers: HeaderMap,
    RawQuery(query): RawQuery,
) -> Response {
    let scope = match scope_of(&headers) {
        Ok(scope) => scope,
        Err(response) => return *response,
    };
    answer(journals::inventory_ledger(
        graph.as_ref(),
        &scope,
        &query_object(query.as_deref()),
    ))
}

async fn create_petty_cash_fund(
    State(graph): GraphState,
    headers: HeaderMap,
    payload: Option<Json<Value>>,
) -> Response {
    let scope = match scope_of(&headers) {
        Ok(scope) => scope,
        Err(response) => return *response,
    };
    answer(papers::create_petty_cash_fund(
        graph.as_ref(),
        &scope,
        &body_of(payload),
    ))
}

async fn list_petty_cash_funds(State(graph): GraphState, headers: HeaderMap) -> Response {
    let scope = match scope_of(&headers) {
        Ok(scope) => scope,
        Err(response) => return *response,
    };
    answer(papers::list_petty_cash_funds(graph.as_ref(), &scope))
}

async fn create_petty_cash_entry(
    State(graph): GraphState,
    headers: HeaderMap,
    payload: Option<Json<Value>>,
) -> Response {
    let scope = match scope_of(&headers) {
        Ok(scope) => scope,
        Err(response) => return *response,
    };
    answer(papers::create_petty_cash_entry(
        graph.as_ref(),
        &scope,
        &body_of(payload),
    ))
}

async fn list_petty_cash_entries(
    State(graph): GraphState,
    headers: HeaderMap,
    RawQuery(query): RawQuery,
) -> Response {
    let scope = match scope_of(&headers) {
        Ok(scope) => scope,
        Err(response) => return *response,
    };
    answer(papers::list_petty_cash_entries(
        graph.as_ref(),
        &scope,
        &query_object(query.as_deref()),
    ))
}

async fn create_reconciliation(
    State(graph): GraphState,
    headers: HeaderMap,
    mode: LedgerReadMode,
    payload: Option<Json<Value>>,
) -> Response {
    use crate::journal_trust::{self, JournalMode};

    let book = match journal_trust::requested_book(&headers) {
        Ok(book) => book,
        Err(error) => return answer(Err(error)),
    };
    let mode = mode
        .map(|axum::Extension(mode)| Ok(mode))
        .unwrap_or_else(|| journal_trust::mode(graph.as_ref(), book));
    let payload = body_of(payload);
    match mode {
        Ok(JournalMode::Protected(trust)) => {
            let (context, key) =
                match crate::journal_workflow::trusted_journal_admission(&graph, &headers, book) {
                    Ok(admission) => admission,
                    Err(response) => return *response,
                };
            let mut response = answer((|| {
                let authority = trust.load(graph.as_ref(), &context)?;
                security_services::enforcement::integration::application::save_bank_reconciliation(
                    graph.as_ref(),
                    &context,
                    &authority,
                    &payload,
                    key,
                    trust.ledger_report_budget,
                    trust.evaluation_budget,
                    trust.ledger_report_work_limit,
                    papers::protected_bank_reconciliation,
                )
            })());
            response.headers_mut().insert(
                axum::http::header::CACHE_CONTROL,
                axum::http::HeaderValue::from_static("no-store"),
            );
            response
        }
        Ok(JournalMode::Legacy) => {
            let scope = match scope_of(&headers) {
                Ok(scope) => scope,
                Err(response) => return *response,
            };
            answer(papers::create_bank_reconciliation(
                graph.as_ref(),
                &scope,
                &payload,
            ))
        }
        Err(error) => answer(Err(error)),
    }
}

async fn list_reconciliations(
    State(graph): GraphState,
    headers: HeaderMap,
    RawQuery(query): RawQuery,
    mode: LedgerReadMode,
) -> Response {
    if let Some(response) =
        crate::journal_read::reconciliation_response(&graph, &headers, mode, None, query.as_deref())
    {
        return response;
    }
    let scope = match scope_of(&headers) {
        Ok(scope) => scope,
        Err(response) => return *response,
    };
    answer(papers::list_bank_reconciliations(
        graph.as_ref(),
        &scope,
        &query_object(query.as_deref()),
    ))
}

async fn latest_reconciliation(
    State(graph): GraphState,
    headers: HeaderMap,
    Path(bank_account): Path<String>,
    mode: LedgerReadMode,
    RawQuery(query): RawQuery,
) -> Response {
    if let Some(response) = crate::journal_read::reconciliation_response(
        &graph,
        &headers,
        mode,
        Some(&bank_account),
        query.as_deref(),
    ) {
        return response;
    }
    let scope = match scope_of(&headers) {
        Ok(scope) => scope,
        Err(response) => return *response,
    };
    answer(papers::latest_bank_reconciliation(
        graph.as_ref(),
        &scope,
        &bank_account,
    ))
}

async fn create_statement(
    State(graph): GraphState,
    headers: HeaderMap,
    payload: Option<Json<Value>>,
) -> Response {
    let scope = match scope_of(&headers) {
        Ok(scope) => scope,
        Err(response) => return *response,
    };
    answer(papers::create_statement_of_affairs(
        graph.as_ref(),
        &scope,
        &body_of(payload),
    ))
}

async fn list_statements(State(graph): GraphState, headers: HeaderMap) -> Response {
    let scope = match scope_of(&headers) {
        Ok(scope) => scope,
        Err(response) => return *response,
    };
    answer(papers::list_statements_of_affairs(graph.as_ref(), &scope))
}

async fn statement_on(
    State(graph): GraphState,
    headers: HeaderMap,
    Path(as_of_date): Path<String>,
) -> Response {
    let scope = match scope_of(&headers) {
        Ok(scope) => scope,
        Err(response) => return *response,
    };
    answer(papers::statement_of_affairs_on(
        graph.as_ref(),
        &scope,
        &as_of_date,
    ))
}

async fn create_capital(
    State(graph): GraphState,
    headers: HeaderMap,
    payload: Option<Json<Value>>,
) -> Response {
    let scope = match scope_of(&headers) {
        Ok(scope) => scope,
        Err(response) => return *response,
    };
    answer(papers::create_capital_calculation(
        graph.as_ref(),
        &scope,
        &body_of(payload),
    ))
}

async fn list_capital(State(graph): GraphState, headers: HeaderMap) -> Response {
    let scope = match scope_of(&headers) {
        Ok(scope) => scope,
        Err(response) => return *response,
    };
    answer(papers::list_capital_calculations(graph.as_ref(), &scope))
}

async fn get_capital(
    State(graph): GraphState,
    headers: HeaderMap,
    Path(calc_id): Path<String>,
) -> Response {
    let scope = match scope_of(&headers) {
        Ok(scope) => scope,
        Err(response) => return *response,
    };
    answer(papers::get_capital_calculation(
        graph.as_ref(),
        &scope,
        &calc_id,
    ))
}

async fn create_control(
    State(graph): GraphState,
    headers: HeaderMap,
    payload: Option<Json<Value>>,
) -> Response {
    let scope = match scope_of(&headers) {
        Ok(scope) => scope,
        Err(response) => return *response,
    };
    answer(papers::create_control_account(
        graph.as_ref(),
        &scope,
        &body_of(payload),
    ))
}

async fn list_control(
    State(graph): GraphState,
    headers: HeaderMap,
    RawQuery(query): RawQuery,
) -> Response {
    let scope = match scope_of(&headers) {
        Ok(scope) => scope,
        Err(response) => return *response,
    };
    answer(papers::list_control_accounts(
        graph.as_ref(),
        &scope,
        &query_object(query.as_deref()),
    ))
}

async fn create_receipts_payments(
    State(graph): GraphState,
    headers: HeaderMap,
    payload: Option<Json<Value>>,
) -> Response {
    let scope = match scope_of(&headers) {
        Ok(scope) => scope,
        Err(response) => return *response,
    };
    answer(papers::create_receipts_payments(
        graph.as_ref(),
        &scope,
        &body_of(payload),
    ))
}

async fn list_receipts_payments(State(graph): GraphState, headers: HeaderMap) -> Response {
    let scope = match scope_of(&headers) {
        Ok(scope) => scope,
        Err(response) => return *response,
    };
    answer(papers::list_receipts_payments(graph.as_ref(), &scope))
}

async fn create_conversion(
    State(graph): GraphState,
    headers: HeaderMap,
    payload: Option<Json<Value>>,
) -> Response {
    let scope = match scope_of(&headers) {
        Ok(scope) => scope,
        Err(response) => return *response,
    };
    answer(papers::create_single_entry_conversion(
        graph.as_ref(),
        &scope,
        &body_of(payload),
    ))
}

async fn list_conversions(State(graph): GraphState, headers: HeaderMap) -> Response {
    let scope = match scope_of(&headers) {
        Ok(scope) => scope,
        Err(response) => return *response,
    };
    answer(papers::list_single_entry_conversions(
        graph.as_ref(),
        &scope,
    ))
}

async fn create_estimation(
    State(graph): GraphState,
    headers: HeaderMap,
    payload: Option<Json<Value>>,
) -> Response {
    let scope = match scope_of(&headers) {
        Ok(scope) => scope,
        Err(response) => return *response,
    };
    answer(papers::create_profit_estimation(
        graph.as_ref(),
        &scope,
        &body_of(payload),
    ))
}

async fn list_estimations(State(graph): GraphState, headers: HeaderMap) -> Response {
    let scope = match scope_of(&headers) {
        Ok(scope) => scope,
        Err(response) => return *response,
    };
    answer(papers::list_profit_estimations(graph.as_ref(), &scope))
}

/// The ledger services' reads are open to a Book whose journal is not protected; a protected journal is read only through its
/// protected reports, which check who may read it, so these refuse it rather than go round that check.
fn ledger_checks_open(
    graph: &(impl store::Graph + ?Sized),
    scope: &store::BookScope,
) -> Result<(), store::StoreError> {
    match crate::journal_trust::mode(graph, &scope.book_id)? {
        crate::journal_trust::JournalMode::Legacy => Ok(()),
        crate::journal_trust::JournalMode::Protected(_) => Err(store::StoreError::BadRequest(
            "A Book with a protected journal is read through its protected reports; these ledger checks are not open to it yet."
                .into(),
        )),
    }
}

/// `GET /ledger/checks`: every integrity check over the Book and the grade it earned.
async fn ledger_integrity_checks(State(graph): GraphState, headers: HeaderMap) -> Response {
    let scope = match scope_of(&headers) {
        Ok(scope) => scope,
        Err(response) => return *response,
    };
    answer(
        ledger_checks_open(graph.as_ref(), &scope)
            .and_then(|()| ledger_checks::integrity(graph.as_ref(), &scope)),
    )
}

/// `GET /ledger/diagnostics`: what looks wrong in the Book's records.
async fn ledger_diagnostics(State(graph): GraphState, headers: HeaderMap) -> Response {
    let scope = match scope_of(&headers) {
        Ok(scope) => scope,
        Err(response) => return *response,
    };
    answer(
        ledger_checks_open(graph.as_ref(), &scope)
            .and_then(|()| ledger_checks::diagnostics(graph.as_ref(), &scope)),
    )
}

/// `POST /ledger/query`: posted lines by filter, a page at a time, with totals.
async fn ledger_query(
    State(graph): GraphState,
    headers: HeaderMap,
    payload: Option<Json<Value>>,
) -> Response {
    let scope = match scope_of(&headers) {
        Ok(scope) => scope,
        Err(response) => return *response,
    };
    let asked = body_of(payload);
    answer(
        ledger_checks_open(graph.as_ref(), &scope)
            .and_then(|()| ledger_checks::query(graph.as_ref(), &scope, &asked)),
    )
}

/// `GET /ledger/accounts/{account_number}/statement`: one account's statement with its running balance.
async fn ledger_account_statement(
    State(graph): GraphState,
    headers: HeaderMap,
    Path(account_number): Path<String>,
    RawQuery(query): RawQuery,
) -> Response {
    let scope = match scope_of(&headers) {
        Ok(scope) => scope,
        Err(response) => return *response,
    };
    let asked = query_object(query.as_deref());
    answer(
        ledger_checks_open(graph.as_ref(), &scope).and_then(|()| {
            ledger_checks::statement(graph.as_ref(), &scope, &account_number, &asked)
        }),
    )
}

/// `GET /ledger/as-known`: the Book's movements in a window as they had been recorded by a moment.
async fn ledger_as_known(
    State(graph): GraphState,
    headers: HeaderMap,
    RawQuery(query): RawQuery,
) -> Response {
    let scope = match scope_of(&headers) {
        Ok(scope) => scope,
        Err(response) => return *response,
    };
    let asked = query_object(query.as_deref());
    answer(
        ledger_checks_open(graph.as_ref(), &scope)
            .and_then(|()| ledger_checks::as_known(graph.as_ref(), &scope, &asked)),
    )
}

/// `POST /ledger/reconcile`: two lists of rows matched, ties left for a person.
async fn ledger_reconcile(headers: HeaderMap, payload: Option<Json<Value>>) -> Response {
    if let Err(response) = scope_of(&headers) {
        return *response;
    }
    answer(ledger_checks::reconcile(&body_of(payload)))
}

/// `GET /ledger/entries/{entry_id}/trace`: the entries linked to one.
async fn ledger_trace(
    State(graph): GraphState,
    headers: HeaderMap,
    Path(entry_id): Path<String>,
) -> Response {
    let scope = match scope_of(&headers) {
        Ok(scope) => scope,
        Err(response) => return *response,
    };
    answer(
        ledger_checks_open(graph.as_ref(), &scope)
            .and_then(|()| ledger_checks::trace(graph.as_ref(), &scope, &entry_id)),
    )
}

/// The service's own paths, and the same routes under the record prefix.
pub fn router(graph: GraphHandle) -> Router {
    let mut router = Router::new();
    for prefix in ["/accounting", "/records/accounting"] {
        router = router
            .route(
                &format!("{prefix}/accounts"),
                post(create_account).get(list_accounts),
            )
            .route(
                &format!("{prefix}/accounts/reclassify"),
                post(reclassify_account),
            )
            .route(
                &format!("{prefix}/accounts/:account_number"),
                get(get_account).put(update_account).delete(delete_account),
            )
            .route(
                &format!("{prefix}/accounts/:account_number/period-activity"),
                get(period_activity),
            )
            // the ledger's own edges answer this one: the lines that moved the account, walked to from the account
            .route(
                &format!("{prefix}/accounts/:account_number/postings"),
                get(account_postings),
            )
            .route(
                &format!("{prefix}/offline-device-quarantines"),
                post(crate::device_quarantine::quarantine),
            )
            .route(
                &format!("{prefix}/journal-reviews"),
                post(crate::journal_workflow::start),
            )
            .route(
                &format!("{prefix}/journal-reviews/:review_id/:operation"),
                post(crate::journal_workflow::advance),
            )
            .route(
                &format!("{prefix}/journal-entries"),
                post(create_entry).get(list_entries),
            )
            .route(
                &format!("{prefix}/journal-delegation-challenges"),
                post(crate::journal_delegation::challenge),
            )
            .route(
                &format!("{prefix}/delegated-journals"),
                post(crate::journal_delegation::post_entry),
            )
            .route(
                &format!("{prefix}/journal-entries/:entry_id"),
                get(get_entry).put(update_entry).delete(delete_entry),
            )
            // a note becomes the posting it describes: one door, because posting is not editing
            .route(
                &format!("{prefix}/journal-entries/:entry_id/post"),
                post(post_draft),
            )
            // a posted entry is not edited, so a mistake is answered by the entry that undoes it
            .route(
                &format!("{prefix}/journal-entries/:entry_id/reverse"),
                post(reverse_entry),
            )
            .route(&format!("{prefix}/ledger/integrity"), get(integrity))
            .route(
                &format!("{prefix}/ledger/checks"),
                get(ledger_integrity_checks),
            )
            .route(
                &format!("{prefix}/ledger/diagnostics"),
                get(ledger_diagnostics),
            )
            .route(&format!("{prefix}/ledger/query"), post(ledger_query))
            .route(
                &format!("{prefix}/ledger/accounts/:account_number/statement"),
                get(ledger_account_statement),
            )
            .route(&format!("{prefix}/ledger/as-known"), get(ledger_as_known))
            .route(
                &format!("{prefix}/ledger/reconcile"),
                post(ledger_reconcile),
            )
            .route(
                &format!("{prefix}/ledger/entries/:entry_id/trace"),
                get(ledger_trace),
            )
            .route(
                &format!("{prefix}/ledger/checkpoint-candidate"),
                get(checkpoint_candidate),
            )
            .route(
                &format!("{prefix}/ledger/recovery-readiness"),
                get(recovery_readiness),
            )
            // what the tax posted over a period adds up to, and whether the Book holds a tax account at all
            .route(&format!("{prefix}/tax"), get(tax_due))
            // each tax's own account: what it was owed, what it charged and took back, and what was paid over
            .route(&format!("{prefix}/tax-ledger"), get(tax_ledger))
            .route(&format!("{prefix}/tax-ledger/settle"), post(settle_tax))
            // how the business is doing to any day: what it made, what it is owed, what it holds and what is not yet posted
            // matching a statement against the cash book: the working paper the older door records is not the
            // matching itself, so the proof has an address of its own
            .route(
                &format!("{prefix}/bank-reconciliation/match"),
                post(reconcile_bank),
            )
            .route(
                &format!("{prefix}/aged-receivables"),
                get(list_aged_receivables),
            )
            // the other side of the same question: what this business owes, to whom, and how late
            .route(&format!("{prefix}/aged-payables"), get(list_aged_payables))
            .route(&format!("{prefix}/progress"), get(progress))
            // the taxes this Book charges, by rate and date, and what they come to on a document
            .route(&format!("{prefix}/taxes"), post(save_tax).get(list_taxes))
            .route(&format!("{prefix}/taxes/seed"), post(seed_taxes))
            .route(&format!("{prefix}/taxes/compute"), post(compute_tax))
            .route(&format!("{prefix}/taxes/retire"), post(retire_tax))
            // a month that has been reported on can be locked, and then nothing more is posted into it
            .route(
                &format!("{prefix}/closed-periods"),
                post(close_period).get(closed_periods),
            )
            // what this Book measures itself by: rows a person can add to, not figures the engine decided on
            .route(
                &format!("{prefix}/measures"),
                get(list_measures).post(create_measure),
            )
            .route(
                &format!("{prefix}/measures/standard"),
                post(install_standard_measures),
            )
            .route(&format!("{prefix}/measures/:name"), delete(delete_measure))
            // a fact stated in a person's words - money spent on something, money received for something - posted by
            // the engine against the Book's own chart rather than by asking the person to choose two accounts
            .route(&format!("{prefix}/facts"), post(record_fact))
            // a month closed by mistake is opened again by an act that says so, with the day and the reason kept
            .route(
                &format!("{prefix}/closed-periods/reopen"),
                post(reopen_period),
            )
            // a foreign debt paid at a different rate records the difference, and a period end restates what is held:
            // both are records of what happened, never a movement of money
            .route(
                &format!("{prefix}/book-currency"),
                get(book_money).post(change_book_money),
            )
            // the financial year a day is in, which need not start in January
            .route(
                &format!("{prefix}/financial-year"),
                get(financial_year).post(change_financial_year),
            )
            // the days a business works, and its holidays
            .route(
                &format!("{prefix}/working-days"),
                get(read_working_days).post(change_working_week),
            )
            .route(
                &format!("{prefix}/time-zone"),
                get(read_time_zone).post(change_time_zone),
            )
            .route(&format!("{prefix}/time-zones"), get(list_time_zones))
            // the places a Book is in, each for a reason and with its days, and which apply on a day
            .route(
                &format!("{prefix}/jurisdiction"),
                get(read_places).post(state_place),
            )
            .route(&format!("{prefix}/jurisdiction/:id"), delete(remove_place))
            .route(&format!("{prefix}/jurisdiction/:id/end"), post(end_place))
            .route(&format!("{prefix}/jurisdictions"), get(list_places))
            // the accounting standard the Book reports under, from a day
            .route(
                &format!("{prefix}/reporting-standard"),
                get(read_reporting_standard).post(state_reporting_standard),
            )
            .route(
                &format!("{prefix}/sale-terms"),
                get(read_sale_terms).post(state_sale_terms),
            )
            .route(
                &format!("{prefix}/economic-events"),
                get(read_economic_events).post(record_economic_event),
            )
            // the Book's own groups of accounts, each from a day, and their totals on a day
            .route(
                &format!("{prefix}/account-groups"),
                get(read_account_groups).post(make_account_group),
            )
            .route(
                &format!("{prefix}/account-groups/change"),
                post(change_account_group),
            )
            .route(
                &format!("{prefix}/account-groups/place"),
                post(place_in_account_group),
            )
            .route(
                &format!("{prefix}/account-groups/:key"),
                delete(remove_account_group),
            )
            .route(&format!("{prefix}/calendars"), get(list_calendars))
            .route(&format!("{prefix}/calendars/day"), get(day_in_calendars))
            .route(&format!("{prefix}/working-days/day"), get(read_working_day))
            .route(
                &format!("{prefix}/working-days/holidays"),
                post(add_holiday),
            )
            .route(
                &format!("{prefix}/working-days/open-days"),
                post(add_open_day),
            )
            .route(
                &format!("{prefix}/working-days/:id"),
                delete(remove_from_working_days),
            )
            // what comes back by itself, such as the rent
            .route(
                &format!("{prefix}/repeating-entries"),
                get(list_repeating).post(create_repeating),
            )
            .route(
                &format!("{prefix}/repeating-entries/post"),
                post(post_repeating),
            )
            .route(
                &format!("{prefix}/repeating-entries/:id/skip"),
                post(skip_repeating),
            )
            .route(
                &format!("{prefix}/repeating-entries/:id/stop"),
                post(stop_repeating),
            )
            .route(&format!("{prefix}/fx-settlement"), post(settle_foreign))
            .route(&format!("{prefix}/fx-revaluation"), post(revalue_foreign))
            // the documents held in another money, so a restatement can start from the books rather than from memory
            .route(&format!("{prefix}/fx-balances"), get(fx_balances))
            // the rate difference alone, for a payment the cash book already recorded
            .route(&format!("{prefix}/fx-difference"), post(fx_difference))
            // what the rate did over a period, read from what the ledger posted rather than worked out here
            .route(
                &format!("{prefix}/exchange-differences"),
                get(exchange_differences),
            )
            .route(&format!("{prefix}/ledgers/:account_number"), get(ledger))
            .route(
                &format!("{prefix}/sales-journal"),
                post(create_sale).get(list_sales),
            )
            .route(&format!("{prefix}/sales-journal/:entry_id"), get(get_sale))
            .route(
                &format!("{prefix}/purchases-journal"),
                post(create_purchase).get(list_purchases),
            )
            // the ordinary costs of being open: rent, fuel, wages, bank charges, a licence
            .route(
                &format!("{prefix}/expenses-journal"),
                post(create_expense).get(list_expenses),
            )
            // a month's profit has to be true even when the paperwork is late: a cost used but not billed, and money
            // paid now for something used later
            // one thing in a Book, by the words or the reference somebody remembers
            .route(&format!("{prefix}/find"), get(find_in_the_book))
            // the part of what customers owe the business does not expect to see: an estimate, adjusted rather than re-posted
            .route(
                &format!("{prefix}/doubtful-debts"),
                post(provide_for_doubtful_debts).get(list_doubtful_debt_provisions),
            )
            // a year's profit moved to equity, once its months are closed
            .route(
                &format!("{prefix}/year-end-close"),
                post(close_the_year).get(list_closed_years),
            )
            // stock that is not what the books say: a shortage charges the month, a surplus puts it back
            .route(
                &format!("{prefix}/stock-adjustments"),
                post(adjust_stock).get(list_stock_adjustments),
            )
            // an amount that could not be placed, moved into the account it was always meant for
            .route(
                &format!("{prefix}/suspense/clear"),
                post(clear_from_suspense),
            )
            // a customer who will not pay is a cost of trading: the debt comes out of receivables and into the month
            .route(
                &format!("{prefix}/bad-debts"),
                post(write_off_bad_debt).get(list_bad_debts),
            )
            // a Book has one first day: what the business already held and already owed, stated once
            .route(
                &format!("{prefix}/opening-balances"),
                post(post_opening_balances).get(read_opening_balances),
            )
            .route(
                &format!("{prefix}/accruals"),
                post(record_accrual).get(list_accruals),
            )
            .route(&format!("{prefix}/accruals/reverse"), post(reverse_accrual))
            .route(
                &format!("{prefix}/prepayments"),
                post(record_prepayment).get(list_prepayments),
            )
            .route(
                &format!("{prefix}/prepayments/release"),
                post(release_prepayment),
            )
            // the wear on what the business keeps, read from the asset register and posted to the books
            .route(
                &format!("{prefix}/depreciation"),
                post(post_depreciation_month).get(list_depreciation_posted),
            )
            .route(
                &format!("{prefix}/depreciation/one"),
                post(post_depreciation_entry),
            )
            .route(
                &format!("{prefix}/depreciation/unposted"),
                get(unposted_depreciation),
            )
            // a month's wages: what the work cost, what the staff are owed, and what is held for somebody else
            .route(
                &format!("{prefix}/payroll"),
                post(post_payroll).get(list_payroll),
            )
            // the run behind it: who is paid, what is taken off, approved before it reaches the books
            .route(
                &format!("{prefix}/pay-runs"),
                post(open_pay_run).get(list_pay_runs),
            )
            .route(
                &format!("{prefix}/pay-runs/:run_id"),
                get(get_pay_run).put(change_pay_run),
            )
            .route(
                &format!("{prefix}/pay-runs/:run_id/approve"),
                post(approve_pay_run),
            )
            .route(
                &format!("{prefix}/pay-runs/:run_id/cancel"),
                post(cancel_pay_run),
            )
            .route(
                &format!("{prefix}/pay-runs/:run_id/post"),
                post(post_pay_run),
            )
            .route(
                &format!("{prefix}/cash-receipts-journal"),
                post(create_receipt).get(list_receipts),
            )
            .route(
                &format!("{prefix}/cash-disbursements-journal"),
                post(create_disbursement).get(list_disbursements),
            )
            .route(
                &format!("{prefix}/sales-returns-journal"),
                post(create_sales_return),
            )
            .route(
                &format!("{prefix}/purchases-returns-journal"),
                post(create_purchases_return),
            )
            .route(
                &format!("{prefix}/vendor-bills"),
                post(create_vendor_bill).get(list_vendor_bills),
            )
            .route(
                &format!("{prefix}/subsidiary-ledgers/accounts-receivable"),
                get(receivables),
            )
            .route(
                &format!("{prefix}/subsidiary-ledgers/accounts-payable"),
                get(payables),
            )
            .route(
                &format!("{prefix}/subsidiary-ledgers/fixed-assets"),
                get(fixed_asset_ledger),
            )
            .route(
                &format!("{prefix}/subsidiary-ledgers/inventory"),
                get(inventory),
            )
            .route(
                &format!("{prefix}/petty-cash-funds"),
                post(create_petty_cash_fund).get(list_petty_cash_funds),
            )
            .route(
                &format!("{prefix}/petty-cash-entries"),
                post(create_petty_cash_entry).get(list_petty_cash_entries),
            )
            .route(
                &format!("{prefix}/bank-reconciliation"),
                post(create_reconciliation).get(list_reconciliations),
            )
            .route(
                &format!("{prefix}/bank-reconciliation/latest/:bank_account"),
                get(latest_reconciliation),
            )
            .route(
                &format!("{prefix}/statements-of-affairs"),
                post(create_statement).get(list_statements),
            )
            .route(
                &format!("{prefix}/statements-of-affairs/:as_of_date"),
                get(statement_on),
            )
            .route(
                &format!("{prefix}/capital-calculations"),
                post(create_capital).get(list_capital),
            )
            .route(
                &format!("{prefix}/capital-calculations/:calc_id"),
                get(get_capital),
            )
            .route(
                &format!("{prefix}/control-accounts"),
                post(create_control).get(list_control),
            )
            .route(
                &format!("{prefix}/receipts-payments"),
                post(create_receipts_payments).get(list_receipts_payments),
            )
            .route(
                &format!("{prefix}/single-entry-conversions"),
                post(create_conversion).get(list_conversions),
            )
            .route(
                &format!("{prefix}/profit-estimations"),
                post(create_estimation).get(list_estimations),
            )
            // the book itself: every account's movements over one window, with what it opened and closed on
            .route(&format!("{prefix}/general-ledger"), get(general_ledger))
            .route(&format!("{prefix}/trial-balance"), get(trial_balance))
            .route(&format!("{prefix}/income-statement"), get(income_statement))
            .route(&format!("{prefix}/balance-sheet"), get(balance_sheet))
            .route(&format!("{prefix}/cash-flow"), get(cash_flow));
    }
    router.with_state(graph)
}
