//! accounting-service on HTTP: the chart of accounts, the journal, and the reports over it.

use accounting::accruals;
use accounting::aged_payables;
use accounting::aged_receivables;
use accounting::bad_debts;
use accounting::bank_reconciliation;
use accounting::bookkeeping as papers;
use accounting::depreciation;
use accounting::doubtful_debts;
use accounting::expenses;
use accounting::find;
use accounting::fx_revaluation;
use accounting::fx_settlement;
use accounting::ledger_book as book;
use accounting::measures;
use accounting::opening_balances;
use accounting::payroll;
use accounting::periods;
use accounting::progress as progress_service;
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
use serde_json::{json, Value};

use crate::records::{answer, query_object, scope_of, GraphHandle};

type GraphState = State<GraphHandle>;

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

async fn list_accounts(State(graph): GraphState, headers: HeaderMap) -> Response {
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
) -> Response {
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
) -> Response {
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

async fn create_entry(
    State(graph): GraphState,
    headers: HeaderMap,
    payload: Option<Json<Value>>,
) -> Response {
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

async fn list_entries(
    State(graph): GraphState,
    headers: HeaderMap,
    RawQuery(query): RawQuery,
) -> Response {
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
) -> Response {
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
    headers: HeaderMap,
    Path(entry_id): Path<String>,
    payload: Option<Json<Value>>,
) -> Response {
    let scope = match scope_of(&headers) {
        Ok(scope) => scope,
        Err(response) => return *response,
    };
    let corrected = payload
        .as_ref()
        .and_then(|Json(body)| body.get("entry_date"))
        .and_then(Value::as_str)
        .map(str::to_owned);
    answer(book::reverse_entry(
        graph.as_ref(),
        &scope,
        &entry_id,
        corrected.as_deref(),
    ))
}

async fn integrity(State(graph): GraphState, headers: HeaderMap) -> Response {
    let scope = match scope_of(&headers) {
        Ok(scope) => scope,
        Err(response) => return *response,
    };
    answer(book::verify_chain(graph.as_ref(), &scope))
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
    headers: HeaderMap,
    Json(payload): Json<Value>,
) -> Response {
    let scope = match scope_of(&headers) {
        Ok(scope) => scope,
        Err(response) => return *response,
    };
    answer(periods::close_period(graph.as_ref(), &scope, &payload))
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
    headers: HeaderMap,
    Json(payload): Json<Value>,
) -> Response {
    let scope = match scope_of(&headers) {
        Ok(scope) => scope,
        Err(response) => return *response,
    };
    answer(periods::reopen_period(graph.as_ref(), &scope, &payload))
}

/// `GET /accounting/closed-periods/`: the months closed, and the day the open books begin.
async fn closed_periods(State(graph): GraphState, headers: HeaderMap) -> Response {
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
) -> Response {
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
) -> Response {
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
) -> Response {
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
) -> Response {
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
) -> Response {
    let scope = match scope_of(&headers) {
        Ok(scope) => scope,
        Err(response) => return *response,
    };
    answer(book::income_statement(
        graph.as_ref(),
        &scope,
        &query_object(query.as_deref()),
    ))
}

async fn cash_flow(
    State(graph): GraphState,
    headers: HeaderMap,
    RawQuery(query): RawQuery,
) -> Response {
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
) -> Response {
    let scope = match scope_of(&headers) {
        Ok(scope) => scope,
        Err(response) => return *response,
    };
    answer(book::balance_sheet(
        graph.as_ref(),
        &scope,
        &query_object(query.as_deref()),
    ))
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
    payload: Option<Json<Value>>,
) -> Response {
    let scope = match scope_of(&headers) {
        Ok(scope) => scope,
        Err(response) => return *response,
    };
    answer(papers::create_bank_reconciliation(
        graph.as_ref(),
        &scope,
        &body_of(payload),
    ))
}

async fn list_reconciliations(
    State(graph): GraphState,
    headers: HeaderMap,
    RawQuery(query): RawQuery,
) -> Response {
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
) -> Response {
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
                &format!("{prefix}/journal-entries"),
                post(create_entry).get(list_entries),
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
