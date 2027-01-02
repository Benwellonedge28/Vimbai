#![forbid(unsafe_code)]
//! accounting-service: the chart of accounts and the journal written against it.
//!
//! This is the book of record the other services describe. It owns two kinds of record, both
//! Book-scoped: a chart account, and a journal entry. An entry's lines live on the entry rather than
//! as separate nodes, so an entry is written and read as one immutable unit; that is the shape the
//! ledger's correction rule wants, and it is why every report here reads entries rather than lines.
//!
//! Amounts are exact end to end. Every debit and credit is parsed into [`Money`], summed exactly, and
//! stored as a decimal string, so a trial balance over a hundred billion units still adds up.
//!
//! The double-entry rules are the ledger kernel's, checked exactly rather than with the kernel's
//! floating-point tolerance: at least two lines, every line moving exactly one side by a positive
//! amount, and total debits equal to total credits to the last digit.
//!
//! The hash chain is the kernel's too. Each entry is stamped over its business fields and the stamp of
//! the entry before it, so a later change to an earlier entry breaks every stamp after it. New stamps
//! carry amounts as exact decimal strings. Entries written before this port were stamped with the
//! payload's amounts rendered as floating-point numbers, so verification recomputes each entry under
//! the exact rule first and falls back to the older rendering; an entry that only matches the older
//! rendering is reported as legacy-stamped rather than as a broken chain, because it is intact.
//!
//! Behaviours kept as shipped, each pinned:
//!
//! * only entries whose status is `posted` count towards a balance, a ledger, a trial balance or a
//!   statement; a draft or voided entry is kept but moves nothing;
//! * an account's balance is debits less credits when it is debit-normal and credits less debits
//!   otherwise, so an account whose normal side is not the literal `debit` is treated as credit-normal;
//! * a trial balance moves a negative balance to the other column, and calls itself balanced only when
//!   the two columns are equal to the last digit;
//! * the income statement reads the period's activity, not the closing balance. Until 2027-01-01 it left an account out
//!   when its period ran against its natural side, so its profit could disagree with the entries; it now shows that
//!   account with a negative figure, worked out by `vimbai_ledger_services::statements`;
//! * the balance sheet lists every asset, liability and equity account whether or not anything moved,
//!   and carries no profit for the period, so it can legitimately fail to balance;
//! * an account is refused for deletion while any journal line touches it;
//! * a reference number is unique per source module, but only for the six modules the service checks.
//!
//! One behaviour deliberately changed: an entry's stamped fields are immutable. Editing a posted
//! entry used to be allowed, which silently broke its own stamp and every stamp after it, and corrections
//! belong in a reversing entry. A posted entry can therefore not be edited or deleted here, and a draft
//! can be deleted but still not edited.

pub mod account_activity;
pub mod adjustment_journal;
pub mod balance_queries;
pub mod book_context;
pub mod corrections;
pub mod general_journal;
pub mod integrity_status;
pub mod journal_classification;
pub mod journal_queries;
pub mod pagination;
pub mod payments_journal;
pub mod posting_gateway;
pub mod posting_receipts;
pub mod purchases_journal;
pub mod receipts_journal;
pub mod reconciliation;
pub mod registry;
pub mod returns_journal;
pub mod sales_journal;
pub mod service;
pub mod snapshot_queries;

use std::collections::BTreeMap;

use crate::foreign_currency::functional_currency::{as_recorded, former_money, in_present_money};
use crate::periods::fiscal_year::first_day_of_year;
use serde_json::{json, Value};
use vimbai_books::configuration::figures::{money_of, RECORDED_IN};
use vimbai_books::configuration::revisions::CurrencyHistory;
use vimbai_common::Money;
use vimbai_ledger_core::double_entry::{validate_money_lines, ValidationError};
use vimbai_ledger_core::hash_chain::{
    chain_state_from_digests, compute_entry_hash, journal_link_order, EntryDigest, GENESIS_HASH,
};
use vimbai_ledger_core::integrity::hash_chains::stored_journal::{
    admit_stored, is_format_one, stamp_stored, BOOK_FIELD, FORMAT_FIELD, FORMAT_ONE,
};
use vimbai_store::amounts::{wire, WIRE_AMOUNT_SCALE};
use vimbai_store::read::{field, flag, optional, or_default, refused, text};
use vimbai_store::read::{journal_amount, money_or_nothing};
use vimbai_store::{
    created_record, journal_reversal::JournalReversalTarget,
    journal_security::JournalSecurityGuard, BookScope, Graph, Records, StoreError,
    CASH_BANK_ACCOUNT, JOURNAL_DRAFT, JOURNAL_DRAFT_LINE, JOURNAL_ENTRY, JOURNAL_LINE,
    LEDGER_ACCOUNT,
};

/// The source modules whose reference numbers the service keeps unique.
/// The module that closes a year. Its entries are not trading: they move a year's profit to equity, so no report of what
/// an account did should count them as though the business had traded again.
pub const CLOSING_ENTRY_MODULE: &str = vimbai_ledger_services::statements::CLOSING_ENTRY_MODULE;

const REFERENCE_CHECKED: [&str; 23] = [
    // each time an entry comes back it is posted once: the reference names the entry and the day
    super::repeating_entries::SOURCE,
    "Banking",
    // a month's depreciation is computed, not typed, so its reference is the asset and the month: a second run of the same
    // month would double a charge that the books have already taken
    "Depreciation",
    // an expense is typed from a receipt by a person, like a manual entry, so its reference has to be unique or the same
    // cost can be recorded twice without anything noticing
    "ExpensesJournal",
    // an estimate is one per cost per month and a prepayment's month is released once, so the reference says which cost
    // and which month: a second press must be refused rather than charging or spending the same month twice
    "AccrualsJournal",
    "PrepaymentsJournal",
    // a month's wages are worked out once and paid once, so its reference is the payroll's own: a second press must be
    // refused rather than charging the same month's wages twice and owing the staff twice
    "Payroll",
    // a Book has one first day, so the opening set is stated once: a second set must be refused rather than quietly
    // moving the starting point every later month is measured from
    "OpeningBalances",
    // giving up on a debt is a decision with a day: the reference names the debtor and the day, so a second press cannot
    // take the same debt out of the books twice
    "BadDebts",
    // a provision is adjusted once a day: the reference names the day, so a second press cannot charge the month twice
    "DoubtfulDebts",
    // a count is a document with a day: the reference names the thing counted and the day, so a second press cannot take
    // the same shortage out of the books twice
    "StockAdjustments",
    // a year is closed once: the reference is the year, so a second press cannot move the year's profit to equity twice
    CLOSING_ENTRY_MODULE,
    // revenue is earned once per instalment: the reference names the contract, the obligation and the figure now
    // recognised, so a repeat of the same recognition cannot count the same revenue twice while a further instalment,
    // being a different figure, posts as its own entry
    "RevenueRecognition",
    // a clearing moves an amount out of suspense once: the reference names the day, the account and the amount, so
    // pressing the same clearing twice cannot take the same amount out of suspense twice
    "Suspense",
    // a tax is paid over once for the amount it was paid: the reference names the day, the tax account and the figure,
    // so pressing the same payment twice cannot pay the same tax twice while a second, different payment is its own entry
    "TaxLedger",
    // a receipt is a document with a number: the same number twice is the same money recorded twice. Until 2027-01-01 the
    // second was refused only when the Book happened to lack the account it would have been credited to
    "CashReceiptsJournal",
    // a fact stated with a reference is one event: the same reference twice is the same money recorded twice
    "facts",
    // a balance is moved once on a day: the reference names both accounts and the day
    RECLASSIFICATION_MODULE,
    "Invoicing",
    "Multimodal",
    "SupplyChain",
    "Manual",
    "MobileApp",
];

fn zero() -> Money {
    Money::zero()
}

fn is_zero(value: &Money) -> bool {
    *value == zero()
}

// --- the chart of accounts ---

fn account_body(payload: &Value, created_at: &str, updated_at: &str) -> Value {
    json!({
        "name": text(payload, "name"),
        "account_number": text(payload, "account_number"),
        "account_type": or_default(payload, "account_type", "asset"),
        "normal_balance": or_default(payload, "normal_balance", "debit"),
        "description": text(payload, "description"),
        "role": text(payload, "role").trim().to_lowercase(),
        "parent_account_number": payload
            .get("parent_account_number")
            .cloned()
            .unwrap_or(Value::Null),
        "created_at": created_at,
        "updated_at": updated_at,
    })
}

pub fn accounts<G: Graph + ?Sized>(graph: &G, scope: &BookScope) -> Result<Vec<Value>, StoreError> {
    let mut rows = Records::new(graph, LEDGER_ACCOUNT).every_newest_first(scope)?;
    rows.sort_by(|one, two| field(one, "account_number").cmp(field(two, "account_number")));
    Ok(rows)
}

pub(crate) fn account_by_number<G: Graph + ?Sized>(
    graph: &G,
    scope: &BookScope,
    account_number: &str,
) -> Result<Option<Value>, StoreError> {
    Ok(accounts(graph, scope)?
        .into_iter()
        .find(|row| field(row, "account_number") == account_number))
}

fn require_account<G: Graph + ?Sized>(
    graph: &G,
    scope: &BookScope,
    account_number: &str,
) -> Result<Value, StoreError> {
    account_by_number(graph, scope, account_number)?.ok_or(StoreError::NotFound)
}

/// `POST /accounts/`: a chart account, refused when the number is taken.
pub fn create_account<G: Graph + ?Sized>(
    graph: &G,
    scope: &BookScope,
    payload: &Value,
) -> Result<Value, StoreError> {
    let number = text(payload, "account_number");
    if account_by_number(graph, scope, &number)?.is_some() {
        return Err(refused(&format!(
            "Account number {number} already exists for this user."
        )));
    }
    let body = account_body(
        payload,
        &text(payload, "created_at"),
        &text(payload, "updated_at"),
    );
    let saved = Records::new(graph, LEDGER_ACCOUNT).create(scope, &body)?;
    Ok(merge(body, &saved))
}

fn merge(body: Value, saved: &Value) -> Value {
    let mut answer = created_record(saved);
    if let (Some(answer), Some(fields)) = (answer.as_object_mut(), body.as_object()) {
        for (key, value) in fields {
            answer.entry(key.clone()).or_insert_with(|| value.clone());
        }
    }
    answer
}

/// `GET /accounts/{number}`.
pub fn get_account<G: Graph + ?Sized>(
    graph: &G,
    scope: &BookScope,
    account_number: &str,
) -> Result<Value, StoreError> {
    require_account(graph, scope, account_number)
}

/// `GET /accounts/`, in account-number order.
pub fn list_accounts<G: Graph + ?Sized>(graph: &G, scope: &BookScope) -> Result<Value, StoreError> {
    Ok(Value::Array(accounts(graph, scope)?))
}

/// `PUT /accounts/{number}`: only the fields the caller sent change.
/// The purposes an account can be kept for, so the engine can post to a purpose rather than to a name.
///
/// These are the laws of bookkeeping, not one business's vocabulary: every set of accounts has something owed to it, something
/// it owes, what it sold, what it holds, what it has used up and what it keeps for somebody else. A Book says which of its
/// own accounts answers each of these, and what those accounts are called is the business's business.
pub const ROLES: [&str; 29] = [
    "receivable",
    "payable",
    "sales",
    "other_income",
    "sales_returns",
    "purchases_returns",
    "cost_of_sales",
    "inventory",
    "prepaid",
    "accrued",
    "tax_payable",
    "suspense",
    "cash",
    "bank",
    "equity",
    "retained_earnings",
    "share_capital",
    "share_premium",
    "depreciation_expense",
    "accumulated_depreciation",
    "bad_debts",
    "doubtful_expense",
    "doubtful_allowance",
    "stock_adjustment",
    "exchange_gain",
    "exchange_loss",
    "rounding_difference",
    "net_pay_payable",
    "statutory_payable",
];

pub fn update_account<G: Graph + ?Sized>(
    graph: &G,
    scope: &BookScope,
    account_number: &str,
    payload: &Value,
) -> Result<Value, StoreError> {
    let existing = require_account(graph, scope, account_number)?;
    if let Some(role) = payload.get("role").and_then(Value::as_str) {
        let wanted = role.trim().to_lowercase();
        if !wanted.is_empty() {
            if !ROLES.contains(&wanted.as_str()) {
                return Err(refused(&format!(
                    "{wanted} is not a purpose this engine posts by. The purposes are: {}.",
                    ROLES.join(", ")
                )));
            }
            if let Some(holder) = accounts(graph, scope)?.iter().find(|account| {
                field(account, "account_number") != account_number
                    && field(account, "role").eq_ignore_ascii_case(&wanted)
            }) {
                return Err(refused(&format!(
                    "Account {} is already the one this Book keeps for {wanted}, so {account_number} cannot be as well. \
                     Move the purpose to one account, or clear it from the other first.",
                    field(holder, "account_number")
                )));
            }
        }
    }
    let mut body = existing.clone();
    for key in [
        "name",
        "account_type",
        "normal_balance",
        "description",
        "parent_account_number",
        "role",
    ] {
        if let Some(value) = payload.get(key) {
            body[key] = value.clone();
        }
    }
    let changed_at = match text(payload, "updated_at") {
        given if given.is_empty() => {
            vimbai_common::dates::written_at(vimbai_common::clock::moment())
        }
        given => given,
    };
    let body = account_body(&body, field(&existing, "created_at"), &changed_at);
    // changed where it stands: it keeps its id, and every line that was posted to it stays joined to it
    let saved = Records::new(graph, LEDGER_ACCOUNT).update(scope, field(&existing, "id"), &body)?;
    Ok(merge(body, &saved))
}

fn entry_lines(entry: &Value) -> Vec<Value> {
    entry
        .get("lines")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default()
}

fn touches_account(entry: &Value, account_number: &str) -> bool {
    entry_lines(entry)
        .iter()
        .any(|line| field(line, "account_number") == account_number)
}

/// `DELETE /accounts/{number}`: refused while a journal line touches it.
pub fn delete_account<G: Graph + ?Sized>(
    graph: &G,
    scope: &BookScope,
    account_number: &str,
) -> Result<Value, StoreError> {
    let existing = require_account(graph, scope, account_number)?;
    for entry in Records::new(graph, JOURNAL_ENTRY).every_with_children(scope, JOURNAL_LINE)? {
        if touches_account(&entry, account_number) {
            return Err(refused(
                "Account is linked to existing journal entries and cannot be deleted.",
            ));
        }
    }
    Records::new(graph, LEDGER_ACCOUNT).delete(scope, field(&existing, "id"))?;
    Ok(json!({ "ok": true }))
}

// --- the journal ---

/// The journal as it was recorded: what the chain vouches for, and what a correction takes back.
pub(crate) fn recorded<G: Graph + ?Sized>(
    graph: &G,
    scope: &BookScope,
) -> Result<Vec<Value>, StoreError> {
    // the lines are records of their own now, so they are read with the entry rather than out of it
    Records::new(graph, JOURNAL_ENTRY).every_with_children(scope, JOURNAL_LINE)
}

/// The journal as a report adds it up: in the money the Book keeps now, whatever it kept when an entry was made.
fn entries<G: Graph + ?Sized>(graph: &G, scope: &BookScope) -> Result<Vec<Value>, StoreError> {
    in_present_money(graph, scope, recorded(graph, scope)?)
}

fn posted(entry: &Value) -> bool {
    field(entry, "status") == "posted"
}

/// Whether an entry is what the business did. Closing a year is not: that entry empties the year's revenue and cost
/// accounts, and it is dated in the next year, so counting it would take last year's sales off this year's.
fn trading(entry: &Value) -> bool {
    field(entry, "source_module") != CLOSING_ENTRY_MODULE
}

fn dated_on_or_after(entry: &Value, bound: &str) -> bool {
    vimbai_common::dates::on_or_after(field(entry, "entry_date"), bound)
}

fn dated_on_or_before(entry: &Value, bound: &str) -> bool {
    vimbai_common::dates::on_or_before(field(entry, "entry_date"), bound)
}

/// The movements an account saw, as (debit, credit) pairs, from posted entries only.
fn movements<'a>(
    entries: impl IntoIterator<Item = &'a Value>,
    account_number: &str,
    from: Option<&str>,
    until: Option<&str>,
) -> Result<Vec<(Money, Money)>, StoreError> {
    let mut rows = Vec::new();
    for entry in entries.into_iter().filter(|entry| posted(entry)) {
        if let Some(bound) = from {
            if !dated_on_or_after(entry, bound) {
                continue;
            }
        }
        if let Some(bound) = until {
            if !dated_on_or_before(entry, bound) {
                continue;
            }
        }
        for line in entry_lines(entry) {
            if field(&line, "account_number") != account_number {
                continue;
            }
            rows.push((
                journal_amount(&line, "debit")?,
                journal_amount(&line, "credit")?,
            ));
        }
    }
    Ok(rows)
}

fn totals(rows: &[(Money, Money)]) -> (Money, Money) {
    let mut debit = zero();
    let mut credit = zero();
    for (dr, cr) in rows {
        debit = debit.plus(dr);
        credit = credit.plus(cr);
    }
    (debit, credit)
}

fn balance_of(account: &Value, debit: &Money, credit: &Money) -> Money {
    if field(account, "normal_balance") == "debit" {
        debit.minus(credit)
    } else {
        credit.minus(debit)
    }
}

pub fn account_balance<G: Graph + ?Sized>(
    graph: &G,
    scope: &BookScope,
    account: &Value,
    as_of: Option<&str>,
) -> Result<Money, StoreError> {
    let rows = movements(
        &entries(graph, scope)?,
        field(account, "account_number"),
        None,
        as_of,
    )?;
    let (debit, credit) = totals(&rows);
    Ok(balance_of(account, &debit, &credit))
}

/// The source module of a reclassification: a balance moved from one account to another by a posted entry.
pub const RECLASSIFICATION_MODULE: &str = "Reclassification";

/// Move an account's whole balance on a day to another account of the same type, by a posted transfer entry.
///
/// This is how a provisional account a posting opened is moved into the account a person wants it in (ADR-015, item 4):
/// the history of both accounts is kept, the entry says where the balance came from and why, and its reference names both
/// accounts and the day, so pressing it twice moves nothing twice. An account with nothing in it has nothing to move.
pub fn reclassify<G: Graph + ?Sized>(
    graph: &G,
    scope: &BookScope,
    payload: &Value,
) -> Result<Value, StoreError> {
    let from = text(payload, "from_account");
    let to = text(payload, "to_account");
    let day = text(payload, "entry_date");
    if from.trim().is_empty() || to.trim().is_empty() || day.trim().is_empty() {
        return Err(refused(
            "Say which account the balance moves from, which it moves to, and the day it moves.",
        ));
    }
    if from == to {
        return Err(refused(
            "A balance cannot be moved to the account it is already in.",
        ));
    }
    let source = require_account(graph, scope, &from)?;
    let target = require_account(graph, scope, &to)?;
    if field(&source, "account_type") != field(&target, "account_type") {
        return Err(refused(&format!(
            "Account {from} is {} and account {to} is {}. A reclassification moves a balance between accounts of the \
             same kind; anything else is a correction to post as its own entry.",
            field(&source, "account_type"),
            field(&target, "account_type")
        )));
    }
    let rows = movements(&entries(graph, scope)?, &from, None, Some(&day))?;
    let (debit, credit) = totals(&rows);
    let net = debit.minus(&credit);
    if net.is_zero() {
        return Err(refused(&format!(
            "Account {from} holds nothing on {day}, so there is no balance to move."
        )));
    }
    let magnitude = if net > zero() {
        net.clone()
    } else {
        zero().minus(&net)
    };
    let amount = wire(&magnitude);
    let nothing = wire(&zero());
    let (to_line, from_line) = if net > zero() {
        (
            json!({"account_number": to, "debit": amount, "credit": nothing}),
            json!({"account_number": from, "debit": nothing, "credit": amount}),
        )
    } else {
        (
            json!({"account_number": to, "debit": nothing, "credit": amount}),
            json!({"account_number": from, "debit": amount, "credit": nothing}),
        )
    };
    let why = text(payload, "reason");
    let description = if why.trim().is_empty() {
        format!(
            "Balance of {from} {} moved to {to} {}",
            field(&source, "name"),
            field(&target, "name")
        )
    } else {
        format!("Balance of {from} moved to {to}: {}", why.trim())
    };
    create_entry(
        graph,
        scope,
        &json!({
            "entry_date": day,
            "description": description,
            "status": "posted",
            "source_module": RECLASSIFICATION_MODULE,
            "reference_number": format!("RECLASS-{from}-{to}-{day}"),
            "lines": [to_line, from_line],
        }),
    )
}

/// `GET /accounts/{number}/period-activity`: what the account did between two dates.
pub fn account_period_activity<G: Graph + ?Sized>(
    graph: &G,
    scope: &BookScope,
    account_number: &str,
    query: &Value,
) -> Result<Value, StoreError> {
    let account = require_account(graph, scope, account_number)?;
    activity_bounds(query)?;
    period_activity_from(&account, &entries(graph, scope)?, query)
}

fn activity_bounds(query: &Value) -> Result<(String, String), StoreError> {
    let from = optional(query, "start_date").ok_or_else(|| refused("start_date is required"))?;
    let until = optional(query, "end_date").ok_or_else(|| refused("end_date is required"))?;
    Ok((from, until))
}

fn period_activity_from(
    account: &Value,
    journals: &[Value],
    query: &Value,
) -> Result<Value, StoreError> {
    let (from, until) = activity_bounds(query)?;
    let rows = movements(
        journals,
        field(account, "account_number"),
        Some(&from),
        Some(&until),
    )?;
    let (debit, credit) = totals(&rows);
    Ok(json!({
        "total_debits": wire(&debit),
        "total_credits": wire(&credit),
    }))
}

/// What every account has taken up between two dates, signed in the account's own direction.
///
/// This is the one place that decides what "spent" means for a period, so a report comparing a plan against what actually
/// happened reads it here rather than adding journal lines up again. Only posted entries count: a draft moves no money, so
/// counting one would report spending that has not happened. An account with no posted movement is left out rather than
/// listed at nothing, because "no movement" and "moved nothing" are the same answer and the caller already knows both.
///
/// The sign follows the account: a debit-normal account (an expense, an asset) reports debits minus credits, so spending is
/// positive. A credit-normal account (revenue, a liability) reports credits minus debits, so what was earned or raised is
/// positive. Without that, a plan for sales would read as negative earnings.
pub fn posted_activity<G: Graph + ?Sized>(
    graph: &G,
    scope: &BookScope,
    from: &str,
    until: &str,
) -> Result<BTreeMap<String, Money>, StoreError> {
    let mut moved: BTreeMap<String, (Money, Money)> = BTreeMap::new();
    for entry in entries(graph, scope)?.iter().filter(|entry| posted(entry)) {
        if !dated_on_or_after(entry, from) || !dated_on_or_before(entry, until) {
            continue;
        }
        if !trading(entry) {
            continue;
        }
        for line in entry_lines(entry) {
            let account_number = field(&line, "account_number");
            if account_number.is_empty() {
                continue;
            }
            let slot = moved
                .entry(account_number.to_string())
                .or_insert_with(|| (zero(), zero()));
            slot.0 = slot.0.plus(&money_or_nothing(&line, "debit")?);
            slot.1 = slot.1.plus(&money_or_nothing(&line, "credit")?);
        }
    }

    let chart = accounts(graph, scope)?;
    let mut activity: BTreeMap<String, Money> = BTreeMap::new();
    for (account_number, (debit, credit)) in moved {
        let account = chart
            .iter()
            .find(|row| field(row, "account_number") == account_number);
        let signed = match account {
            Some(account) => balance_of(account, &debit, &credit),
            // an account the chart no longer holds: report the debit side, which is what a spending line would mean
            None => debit.minus(&credit),
        };
        if !signed.is_zero() {
            activity.insert(account_number, signed);
        }
    }
    Ok(activity)
}

fn validated_lines(payload: &Value) -> Result<Vec<Value>, StoreError> {
    let rows = payload
        .get("lines")
        .and_then(Value::as_array)
        .map(Vec::as_slice)
        .unwrap_or_default();
    let amounts: Vec<_> = rows
        .iter()
        .map(|line| {
            Ok((
                journal_amount(line, "debit")?,
                journal_amount(line, "credit")?,
            ))
        })
        .collect::<Result<_, StoreError>>()?;
    let checked = validate_money_lines(&amounts);

    if let Some(error) = checked.errors.into_iter().next() {
        let message = match error {
            ValidationError::TooFewLines { .. } => "an entry needs at least two lines".to_string(),
            ValidationError::InvalidAmount { line } => {
                format!("line {line} carries a negative amount")
            }
            ValidationError::LineMovesBothSides { line } => {
                format!("line {line} moves both sides of the entry")
            }
            ValidationError::LineMovesNothing { line } => format!("line {line} moves no money"),
            ValidationError::Unbalanced { debits, credits } => {
                format!(
                    "debits and credits differ: {} against {}",
                    diagnostic_amount(&debits),
                    diagnostic_amount(&credits)
                )
            }
        };
        return Err(refused(&message));
    }

    rows.iter().zip(amounts).enumerate().map(|(index, (line, (debit, credit)))| {
        // The journal, reports and current clients share a six-place encoding. Refuse a posting
        // that encoding cannot preserve rather than persisting something the kernel never validated.
        if [&debit, &credit].into_iter().any(|amount| amount.round(WIRE_AMOUNT_SCALE) != *amount) {
            return Err(refused(&format!(
                "line {index} uses more than {WIRE_AMOUNT_SCALE} supported decimal places; supply an amount within the journal's supported precision"
            )));
        }
        Ok(json!({
            "account_number": text(line, "account_number"),
            "debit": wire(&debit),
            "credit": wire(&credit),
            "description": text(line, "description"),
            "side": if debit.is_zero() { "credit" } else { "debit" },
        }))
    }).collect()
}

/// The lines of an entry, balanced, and each naming an account this Book owns.
pub(crate) fn validated_for_book<G: Graph + ?Sized>(
    graph: &G,
    scope: &BookScope,
    payload: &Value,
) -> Result<Vec<Value>, StoreError> {
    let lines = validated_lines(payload)?;
    for line in &lines {
        let number = field(line, "account_number");
        if account_by_number(graph, scope, number)?.is_none() {
            return Err(refused(&format!(
                "Account number {number} not found or does not belong to user."
            )));
        }
    }
    Ok(lines)
}

fn diagnostic_amount(amount: &Money) -> String {
    if amount.round(WIRE_AMOUNT_SCALE) == *amount {
        amount.to_fixed(WIRE_AMOUNT_SCALE)
    } else {
        amount.to_string()
    }
}

/// The stamped fields of an entry, in the payload shape the kernel hashes.
fn entry_payload(entry_id: &str, entry: &Value) -> Value {
    let lines: Vec<Value> = entry_lines(entry)
        .iter()
        .map(|line| {
            json!({
                "account": field(line, "account_number"),
                "debit": field(line, "debit"),
                "credit": field(line, "credit"),
                "description": field(line, "description"),
            })
        })
        .collect();
    let mut payload = json!({
        "entry_id": entry_id,
        "entry_date": field(entry, "entry_date"),
        "description": field(entry, "description"),
        "reference_number": field(entry, "reference_number"),
        "source_module": field(entry, "source_module"),
        "status": field(entry, "status"),
        "lines": lines,
    });
    // which entry this one corrects is part of what it says, so it is inside the stamp. Only added when there is one:
    // an entry posted before corrections existed was stamped over a payload without this key, and adding it there
    // would fail every one of those hashes for a fact they never carried.
    // so is the money of an entry that is in one the Book used to keep
    for key in ["reverses_entry_id", RECORDED_IN] {
        let said = field(entry, key);
        if !said.is_empty() {
            if let Some(object) = payload.as_object_mut() {
                object.insert(key.into(), json!(said));
            }
        }
    }
    payload
}

/// The same payload as the service stamped it before this port: amounts as floating-point numbers.
fn legacy_payload(entry_id: &str, entry: &Value) -> Value {
    // written the way that service wrote them, as JSON numbers with a point, because the stamp was taken over those characters.
    // Only the old stamps are checked with these; no amount is worked out from them
    let numbers = |text: &str| {
        Money::parse(text)
            .ok()
            .and_then(|amount| amount.to_every_place().parse::<serde_json::Number>().ok())
            .map_or_else(|| json!(0.0), Value::Number)
    };
    let lines: Vec<Value> = entry_lines(entry)
        .iter()
        .map(|line| {
            json!({
                "account": field(line, "account_number"),
                "debit": numbers(field(line, "debit")),
                "credit": numbers(field(line, "credit")),
                "description": field(line, "description"),
            })
        })
        .collect();
    json!({
        "entry_id": entry_id,
        "entry_date": field(entry, "entry_date"),
        "description": field(entry, "description"),
        "reference_number": field(entry, "reference_number"),
        "source_module": field(entry, "source_module"),
        "status": field(entry, "status"),
        "lines": lines,
    })
}

/// The entries in the order they were written, which is the order the chain was stamped in.
///
/// A record's own timestamp is kept to the second, so two entries posted inside one second carry the same one and only
/// the id is left to separate them. That works because an id is minted with the moment and a counter in its leading
/// digits: it ascends with the order the records were written, on one device and across restarts. An id that were
/// merely unique would put two entries of one second in an order of its own choosing, and a chain that is whole would
/// be reported as broken.
fn in_creation_order(mut rows: Vec<Value>) -> Vec<Value> {
    rows.sort_by(|one, two| {
        field(one, "created_at")
            .cmp(field(two, "created_at"))
            .then(field(one, "id").cmp(field(two, "id")))
    });
    rows
}

fn in_chain_order(rows: Vec<Value>) -> Vec<Value> {
    // If links are structurally broken, the chronological walk still gives the
    // digest verifier every row to report, including the disconnected ones.
    let links = rows
        .iter()
        .map(|entry| (field(entry, "prev_hash"), field(entry, "entry_hash")));
    match journal_link_order(links) {
        Some(indexes) => {
            let mut rows: Vec<_> = rows.into_iter().map(Some).collect();
            indexes
                .into_iter()
                .filter_map(|index| rows[index].take())
                .collect()
        }
        None => in_creation_order(rows),
    }
}

fn newest_first(mut rows: Vec<Value>) -> Vec<Value> {
    rows.sort_by(|one, two| {
        field(two, "entry_date")
            .cmp(field(one, "entry_date"))
            .then(field(two, "created_at").cmp(field(one, "created_at")))
    });
    rows
}

/// Every posted journal line dated on or before `until`, as (account, entry id, debit, credit), in the money the Book keeps
/// now. A report built from these can name the exact entries behind each of its figures.
pub(crate) fn posted_lines_through<G: Graph + ?Sized>(
    graph: &G,
    scope: &BookScope,
    until: &str,
) -> Result<Vec<(String, String, Money, Money)>, StoreError> {
    let mut lines = Vec::new();
    for entry in entries(graph, scope)?
        .iter()
        .filter(|entry| posted(entry) && dated_on_or_before(entry, until))
    {
        for line in entry_lines(entry) {
            let account_number = field(&line, "account_number");
            if account_number.is_empty() {
                continue;
            }
            lines.push((
                account_number.to_string(),
                field(entry, "id").to_string(),
                money_or_nothing(&line, "debit")?,
                money_or_nothing(&line, "credit")?,
            ));
        }
    }
    Ok(lines)
}

/// `POST /journal-entries/`: validated, stamped, and stored as one entry.
pub fn create_entry<G: Graph + ?Sized>(
    graph: &G,
    scope: &BookScope,
    payload: &Value,
) -> Result<Value, StoreError> {
    if payload
        .get("reverses_entry_id")
        .is_some_and(|value| !value.is_null() && value.as_str() != Some(""))
    {
        return Err(refused(
            "Use the journal reversal command to correct a posting.",
        ));
    }
    // a draft is a note, not a posting: it is kept outside the journal until somebody posts it
    if or_default(payload, "status", "draft") == "draft" {
        return save_draft(graph, scope, payload);
    }
    write_posting(graph, scope, payload, None, None, None, None)
}

/// Derive the debit total from the same exact validation used when writing the journal.
pub fn protected_journal_amount(payload: &Value) -> Result<Money, StoreError> {
    validated_lines(payload)?
        .iter()
        .map(|line| journal_amount(line, "debit"))
        .sum()
}

/// Commit a manual journal after matching the guarded command.
pub fn create_protected_entry<G: Graph + ?Sized>(
    graph: &G,
    scope: &BookScope,
    payload: &Value,
    security: &JournalSecurityGuard,
) -> Result<Value, StoreError> {
    if field(payload, "status") != "posted"
        || field(payload, "source_module") != "Manual"
        || payload
            .get("reverses_entry_id")
            .is_some_and(|value| !value.is_null())
    {
        return Err(refused(
            "protected manual journals require a posted, non-reversal command",
        ));
    }
    let command = serde_json::to_vec(payload)
        .map_err(|_| refused("protected journal command cannot be encoded"))?;
    security.require_command(scope, &command)?;
    if let Some(previous) = recover_protected_entry(graph, scope, security)? {
        return Ok(previous);
    }
    let result = write_posting(graph, scope, payload, None, None, None, Some(security));
    if matches!(&result, Err(StoreError::Conflict(_))) {
        if let Some(previous) = recover_protected_entry(graph, scope, security)? {
            return Ok(previous);
        }
    }
    result
}

fn recover_protected_entry(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    security: &JournalSecurityGuard,
) -> Result<Option<Value>, StoreError> {
    let Some(mut entry) = graph.store_recover_protected_journal(scope, security)? else {
        return Ok(None);
    };
    let mut lines = entry_lines(&entry);
    lines.sort_by_key(|line| line["line_no"].as_u64());
    entry["lines"] = json!(lines);
    let id = field(&entry, "id");
    let stamp = if is_format_one(&entry) {
        stamp_stored(field(&entry, "prev_hash"), &entry).map_err(|error| error.to_string())
    } else {
        compute_entry_hash(field(&entry, "prev_hash"), &entry_payload(id, &entry))
    }
    .map_err(|_| StoreError::Conflict("protected journal has an invalid integrity stamp".into()))?;
    if stamp != field(&entry, "entry_hash") {
        return Err(StoreError::Conflict(
            "protected journal contents changed after posting".into(),
        ));
    }
    entry["lines"] = json!(lines
        .iter()
        .map(|line| json!({
            "account_number": field(line, "account_number"),
            "debit": field(line, "debit"),
            "credit": field(line, "credit"),
            "description": field(line, "description"),
            "side": field(line, "side"),
        }))
        .collect::<Vec<_>>());
    Ok(Some(entry))
}

pub(crate) fn create_posting_with_receipt<G: Graph + ?Sized>(
    graph: &G,
    scope: &BookScope,
    payload: &Value,
    receipt: vimbai_store::PostingReceipt,
) -> Result<Value, StoreError> {
    write_posting(graph, scope, payload, None, None, Some(receipt), None)
}

/// Write the posting itself. A promotion carries the draft snapshot and keeps its original address.
fn write_posting<G: Graph + ?Sized>(
    graph: &G,
    scope: &BookScope,
    payload: &Value,
    draft: Option<&Value>,
    reverses: Option<&Value>,
    receipt: Option<vimbai_store::PostingReceipt>,
    security: Option<&JournalSecurityGuard>,
) -> Result<Value, StoreError> {
    let lines = validated_for_book(graph, scope, payload)?;

    // a month that has been reported on and closed cannot be written into: last month's figures have been read, filed
    // and acted on, and an entry arriving now with an old date would change them without anybody being told
    let entry_date = text(payload, "entry_date");
    if let Some(refusal) = super::periods::refusal_for(graph, scope, &entry_date)? {
        return Err(refused(&refusal));
    }

    let reference = text(payload, "reference_number");
    let source_module = or_default(payload, "source_module", "Manual");
    let unique_reference =
        !reference.is_empty() && REFERENCE_CHECKED.contains(&source_module.as_str());
    if unique_reference {
        let taken = recorded(graph, scope)?.into_iter().any(|entry| {
            field(&entry, "reference_number") == reference
                && field(&entry, "source_module") == source_module
        });
        if taken {
            return Err(refused(&format!(
                "Journal Entry with reference {reference} already exists for source {source_module}."
            )));
        }
    }

    // the id comes first, because the stamp has to be taken over the id the entry will actually carry
    let entry_id = draft
        .map(|draft| field(draft, "id").to_owned())
        .unwrap_or_else(vimbai_store::minted_id);
    let body = json!({
        "id": entry_id,
        "entry_date": entry_date,
        "description": text(payload, "description"),
        "reference_number": reference,
        "source_module": source_module,
        "status": or_default(payload, "status", "draft"),
        "fraud_flag": or_default(payload, "fraud_flag", "safe"),
        "fraud_score": payload.get("fraud_score").cloned().unwrap_or(json!(0.0)),
        "created_at": text(payload, "created_at"),
        "updated_at": text(payload, "updated_at"),
    });

    let mut body = body;
    if let Some(original) = reverses {
        body["reverses_entry_id"] = json!(field(original, "id"));
    }
    if let Some(code) = former_money(graph, scope, field(payload, RECORDED_IN))? {
        body[RECORDED_IN] = json!(code);
    }

    // a new entry is committed under format 1, which also vouches for its Book, and for its money when it was recorded in money the
    // Book used to keep
    body[FORMAT_FIELD] = json!(FORMAT_ONE);
    body[BOOK_FIELD] = json!(scope.book_id);

    let prev_hash = graph.store_journal_tip(scope)?;

    // the lines are children of the entry, not fields on it, so they are put back for the stamp: the chain has to vouch
    // for what the entry says, and what it says is its lines
    let mut stamping = body.clone();
    if let Some(object) = stamping.as_object_mut() {
        object.insert("lines".into(), Value::Array(lines.clone()));
    }
    // the ledger's one door, whatever this module has already checked: the entry is for this Book, it holds to the ledger's rules,
    // a reversal is the whole mirror of the entry it takes back, and only then is it stamped
    let stamp = admit_stored(&scope.book_id, &stamping, reverses, &prev_hash)
        .map_err(|reason| refused(&format!("The ledger refused this entry: {reason}.")))?;

    let mut stored_body = body.clone();
    stored_body["entry_hash"] = json!(stamp);
    stored_body["prev_hash"] = json!(prev_hash);
    // each line is stamped with the entry it belongs to, so it can be found by account without reading the entries
    let mut held: Vec<Value> = Vec::with_capacity(lines.len());
    for (index, line) in lines.iter().enumerate() {
        let mut line = line.clone();
        if let Some(object) = line.as_object_mut() {
            object.insert("entry_id".into(), json!(entry_id));
            object.insert("line_no".into(), json!(index + 1));
        }
        held.push(line);
    }
    let mut body_without_lines = stored_body.clone();
    if let Some(object) = body_without_lines.as_object_mut() {
        object.remove("lines");
    }
    let journal = Records::new(graph, JOURNAL_ENTRY);
    if let Some(receipt) = receipt {
        return match receipt {
            vimbai_store::PostingReceipt::Expense(expense) => {
                journal.append_expense(scope, &body_without_lines, &held, expense)
            }
            vimbai_store::PostingReceipt::Prepayment(payment) => {
                journal.append_prepayment(scope, &body_without_lines, &held, payment)
            }
            vimbai_store::PostingReceipt::OpeningBalance(opening) => {
                journal.append_opening_balance(scope, &body_without_lines, &held, opening)
            }
            vimbai_store::PostingReceipt::Depreciation(register) => {
                journal.append_depreciation(scope, &body_without_lines, &held, register)
            }
            vimbai_store::PostingReceipt::Accrual(accrual) => {
                journal.append_accrual(scope, &body_without_lines, &held, accrual)
            }
            vimbai_store::PostingReceipt::PrepaymentRelease {
                prepayment_id,
                period,
            } => journal.append_prepayment_release(
                scope,
                &body_without_lines,
                &held,
                prepayment_id,
                period,
            ),
            vimbai_store::PostingReceipt::AccrualReversal(accrual) => {
                journal.append_accrual_reversal(scope, &body_without_lines, &held, accrual)
            }
        };
    }
    let saved = if let Some(security) = security {
        journal.append_protected_journal(
            scope,
            &body_without_lines,
            &held,
            unique_reference,
            security,
        )?
    } else if let Some(draft) = draft {
        journal.promote_journal_draft(scope, draft, &body_without_lines, &held, unique_reference)?
    } else {
        journal.append_journal(scope, &body_without_lines, &held, unique_reference)?
    };
    let mut answer = merge(stored_body, &saved);
    if let Some(object) = answer.as_object_mut() {
        object.insert("lines".into(), Value::Array(lines));
    }
    Ok(answer)
}

// --- drafts: the notes that are not postings ---

/// The drafts in this Book, each with its lines, newest business date first.
fn drafts<G: Graph + ?Sized>(graph: &G, scope: &BookScope) -> Result<Vec<Value>, StoreError> {
    Records::new(graph, JOURNAL_DRAFT).every_with_children(scope, JOURNAL_DRAFT_LINE)
}

fn find_draft<G: Graph + ?Sized>(
    graph: &G,
    scope: &BookScope,
    draft_id: &str,
) -> Result<Option<Value>, StoreError> {
    Ok(drafts(graph, scope)?
        .into_iter()
        .find(|draft| field(draft, "id") == draft_id))
}

/// `POST /journal-entries/` with a status of `draft`: validated exactly as a posting is, then kept as a note.
///
/// The same rules apply because a draft that could not be posted later would be a record of nothing. What it does not
/// get is a place in the journal: no hash, no link, nothing for the chain to vouch for, which is what lets it be edited
/// and thrown away without damaging the books.
fn save_draft<G: Graph + ?Sized>(
    graph: &G,
    scope: &BookScope,
    payload: &Value,
) -> Result<Value, StoreError> {
    let lines = validated_for_book(graph, scope, payload)?;
    let reference = text(payload, "reference_number");
    let body = json!({
        "entry_date": text(payload, "entry_date"),
        "description": text(payload, "description"),
        "reference_number": reference,
        "source_module": or_default(payload, "source_module", "Manual"),
        "status": "draft",
        "created_at": text(payload, "created_at"),
        "updated_at": text(payload, "updated_at"),
    });
    let mut body = body;
    if let Some(present) = CurrencyHistory::read(graph, scope)?.present() {
        body[RECORDED_IN] = json!(present);
    }
    let held: Vec<Value> = lines
        .iter()
        .enumerate()
        .map(|(index, line)| {
            let mut line = line.clone();
            if let Some(object) = line.as_object_mut() {
                object.insert("line_no".into(), json!(index + 1));
            }
            line
        })
        .collect();
    let saved = Records::new(graph, JOURNAL_DRAFT).create_with_children(
        scope,
        &body,
        JOURNAL_DRAFT_LINE,
        &held,
        "draft_id",
    )?;
    let mut answer = merge(body, &saved);
    if let Some(object) = answer.as_object_mut() {
        object.insert("lines".into(), Value::Array(lines));
    }
    Ok(answer)
}

/// `PUT /journal-entries/{id}` on a note: the header may change, the lines may not.
///
/// Rewriting a note's lines would be rewriting the note, and the honest way to do that is to throw it away and write it
/// again. What a person does need is to fix the date, the description or the reference of work still in progress.
fn edit_draft<G: Graph + ?Sized>(
    graph: &G,
    scope: &BookScope,
    draft_id: &str,
    payload: &Value,
) -> Result<Value, StoreError> {
    let Some(draft) = find_draft(graph, scope, draft_id)? else {
        return Err(refused(&format!(
            "No journal entry {draft_id} in this Book."
        )));
    };
    if let Some(lines) = payload.get("lines").and_then(Value::as_array) {
        if !lines.is_empty() {
            return Err(refused(
                "A draft's lines are not edited in place; delete the draft and write it again.",
            ));
        }
    }
    let mut fields = serde_json::Map::new();
    for key in [
        "entry_date",
        "description",
        "reference_number",
        "source_module",
    ] {
        if let Some(value) = payload.get(key) {
            if value != draft.get(key).unwrap_or(&Value::Null) {
                fields.insert(key.into(), value.clone());
            }
        }
    }
    if fields.is_empty() {
        return Ok(draft);
    }
    let edited =
        Records::new(graph, JOURNAL_DRAFT).update(scope, draft_id, &Value::Object(fields))?;
    let mut answer = merge(draft, &edited);
    if let Some(object) = answer.as_object_mut() {
        object.insert("status".into(), json!("draft"));
    }
    Ok(answer)
}

/// `POST /journal-entries/{id}/post`: turn a note into the posting it describes.
///
/// The posting is validated and stamped through the ordinary posting path. The transactional stores
/// commit the journal and consume the matching draft snapshot together.
pub fn post_draft<G: Graph + ?Sized>(
    graph: &G,
    scope: &BookScope,
    draft_id: &str,
) -> Result<Value, StoreError> {
    let Some(draft) = find_draft(graph, scope, draft_id)? else {
        if Records::new(graph, JOURNAL_ENTRY)
            .get(scope, draft_id)
            .is_ok()
        {
            return Err(refused(
                "That entry is already posted; a posted entry is not edited, it is corrected with a reversing entry.",
            ));
        }
        return Err(refused(&format!("No draft {draft_id} in this Book.")));
    };
    let posting = json!({
        "entry_date": field(&draft, "entry_date"),
        "description": field(&draft, "description"),
        "reference_number": field(&draft, "reference_number"),
        "source_module": field(&draft, "source_module"),
        "status": "posted",
        "created_at": field(&draft, "created_at"),
        "lines": entry_lines(&draft),
        // a note written before the Book changed its money is posted in the money it was written in
        RECORDED_IN: money_of(&CurrencyHistory::read(graph, scope)?, &draft),
    });
    write_posting(graph, scope, &posting, Some(&draft), None, None, None)
}

/// `GET /accounts/{number}/postings`: the lines that moved one account, fetched through the ledger's own edges.
///
/// This is the read the `DEBITED`/`CREDITED` edges exist for. Answering it by listing every entry in the Book and
/// filtering would return the same rows today and get slower with every entry posted; walking in from the account does
/// not, which is the difference between having lineage and having an index.
pub fn account_postings<G: Graph + ?Sized>(
    graph: &G,
    scope: &BookScope,
    account_number: &str,
    limit: usize,
) -> Result<Value, StoreError> {
    let rows = Records::new(graph, JOURNAL_ENTRY).lines_for_account(
        scope,
        JOURNAL_LINE,
        account_number,
        limit,
    )?;
    let mut postings: Vec<Value> = Vec::new();
    let mut debits = zero();
    let mut credits = zero();
    // which money an entry was recorded in is known from the whole journal, and only a Book that changed its money needs it
    let present: BTreeMap<(String, String), Value> =
        if CurrencyHistory::read(graph, scope)?.is_empty() {
            BTreeMap::new()
        } else {
            entries(graph, scope)?
                .iter()
                .flat_map(|entry| {
                    let id = field(entry, "id").to_owned();
                    entry_lines(entry)
                        .into_iter()
                        .map(move |line| ((id.clone(), line["line_no"].to_string()), line))
                })
                .collect()
        };
    for row in &rows {
        let line = row.get("l").cloned().unwrap_or(Value::Null);
        let key = (
            field(row, "entry_id").to_owned(),
            line["line_no"].to_string(),
        );
        let line = present.get(&key).cloned().unwrap_or(line);
        let debit = money_or_nothing(&line, "debit")?;
        let credit = money_or_nothing(&line, "credit")?;
        debits = debits.plus(&debit);
        credits = credits.plus(&credit);
        postings.push(json!({
            "entry_id": row.get("entry_id").cloned().unwrap_or(Value::Null),
            "entry_date": row.get("entry_date").cloned().unwrap_or(Value::Null),
            "description": field(&line, "description"),
            "line_no": line.get("line_no").cloned().unwrap_or(Value::Null),
            "debit": wire(&debit),
            "credit": wire(&credit),
        }));
    }
    Ok(json!({
        "account_number": account_number,
        "postings": postings,
        "total_debit": wire(&debits),
        "total_credit": wire(&credits),
    }))
}

/// Produce one account's bounded page from the already scoped posted journal snapshot.
fn account_posting_page(
    journals: &[Value],
    account: &str,
    query: &Value,
) -> Result<Value, StoreError> {
    let limit = query["limit"]
        .as_u64()
        .and_then(|limit| usize::try_from(limit).ok())
        .filter(|limit| *limit > 0)
        .ok_or_else(|| refused("account posting limit is required"))?;
    let mut rows = Vec::new();
    for entry in journals {
        let lines = entry["lines"]
            .as_array()
            .ok_or_else(|| refused("account posting snapshot is incomplete"))?;
        rows.extend(
            lines
                .iter()
                .filter(|line| field(line, "account_number") == account)
                .map(|line| (entry, line)),
        );
    }
    rows.sort_by(|(entry_a, line_a), (entry_b, line_b)| {
        field(entry_b, "entry_date")
            .cmp(field(entry_a, "entry_date"))
            .then(field(line_b, "id").cmp(field(line_a, "id")))
    });
    let start = match optional(query, "after_id") {
        Some(cursor) => rows
            .iter()
            .position(|(_, line)| field(line, "id") == cursor)
            .map(|position| position + 1)
            .ok_or_else(|| refused("account posting cursor is outside the snapshot"))?,
        None => 0,
    };
    let remaining = &rows[start..];
    let has_more = remaining.len() > limit;
    let mut postings = Vec::new();
    let mut debit_total = zero();
    let mut credit_total = zero();
    for (entry, line) in remaining.iter().take(limit) {
        let debit = journal_amount(line, "debit")?;
        let credit = journal_amount(line, "credit")?;
        debit_total = debit_total.plus(&debit);
        credit_total = credit_total.plus(&credit);
        postings.push(json!({
            "id": field(line, "id"), "entry_id": field(entry, "id"), "entry_date": field(entry, "entry_date"),
            "description": field(line, "description"), "line_no": line["line_no"],
            "debit": wire(&debit), "credit": wire(&credit),
        }));
    }
    let next = postings
        .last()
        .filter(|_| has_more)
        .map(|last| field(last, "id"));
    Ok(json!({
        "account_number": account, "postings": postings, "total_debit": wire(&debit_total),
        "total_credit": wire(&credit_total), "has_more": has_more, "next_after_id": next,
    }))
}

/// `GET /journal-entries/{id}`.
pub fn get_entry<G: Graph + ?Sized>(
    graph: &G,
    scope: &BookScope,
    entry_id: &str,
) -> Result<Value, StoreError> {
    match Records::new(graph, JOURNAL_ENTRY).get_with_children(scope, entry_id, JOURNAL_LINE) {
        Ok(entry) => Ok(entry),
        // a draft is not in the journal, so the same address answers for it out of the notes
        Err(_) => find_draft(graph, scope, entry_id)?
            .ok_or_else(|| refused(&format!("No journal entry {entry_id} in this Book."))),
    }
}

/// `GET /journal-entries/`, newest business date first.
pub fn list_entries<G: Graph + ?Sized>(
    graph: &G,
    scope: &BookScope,
    query: &Value,
) -> Result<Value, StoreError> {
    let from = optional(query, "start_date");
    let until = optional(query, "end_date");
    // the notes come too: a person looking at their entries expects the one they have not posted yet to be there,
    // carrying its own status so the list can say it is not in the statements
    let mut all = as_recorded(graph, scope, recorded(graph, scope)?)?;
    let history = CurrencyHistory::read(graph, scope)?;
    for mut draft in drafts(graph, scope)? {
        if let Some(code) = money_of(&history, &draft).map(str::to_owned) {
            draft["currency"] = json!(code);
        }
        all.push(draft);
    }
    let rows: Vec<Value> = all
        .into_iter()
        .filter(|entry| {
            from.as_deref()
                .map(|b| dated_on_or_after(entry, b))
                .unwrap_or(true)
        })
        .filter(|entry| {
            until
                .as_deref()
                .map(|b| dated_on_or_before(entry, b))
                .unwrap_or(true)
        })
        .collect();
    Ok(Value::Array(newest_first(rows)))
}

/// `PUT /journal-entries/{id}`.
///
/// A posted entry is immutable: its stamped fields are what the chain vouches for, so changing one
/// would break its stamp and every stamp after it. Corrections are reversing entries.
pub fn update_entry<G: Graph + ?Sized>(
    graph: &G,
    scope: &BookScope,
    entry_id: &str,
    payload: &Value,
) -> Result<Value, StoreError> {
    let existing = match Records::new(graph, JOURNAL_ENTRY).get(scope, entry_id) {
        Ok(entry) => entry,
        Err(_) => return edit_draft(graph, scope, entry_id, payload),
    };
    if field(&existing, "status") == "posted" {
        return Err(refused(
            "A posted journal entry cannot be edited; correct it with a reversing entry.",
        ));
    }
    let stamped = [
        "entry_date",
        "description",
        "reference_number",
        "source_module",
        "status",
    ];
    if stamped.iter().any(|key| {
        payload
            .get(*key)
            .map(|value| value != existing.get(*key).unwrap_or(&Value::Null))
            .unwrap_or(false)
    }) {
        return Err(refused(
            "A journal entry's stamped fields cannot be edited; correct it with a reversing entry.",
        ));
    }
    Ok(existing)
}

/// `POST /journal-entries/{id}/reverse`: the correcting entry for one that was already posted.
///
/// A posted entry is never edited, so a mistake is answered with an entry that says the opposite. The engine reads the
/// original's own lines and swaps their sides, copying each amount exactly as it stands: no arithmetic is done on the
/// money, so a correction of a thirty-digit figure cannot come back a unit out, and a balanced original reverses to a
/// balanced correction by construction rather than by re-adding.
///
/// `corrected` becomes the entry's date when the caller gives one, and the original's date otherwise - not today's,
/// because this crate has no clock and a correction silently dated on the machine's day would land in whatever period
/// the machine thinks it is. The correction refers back to its original in `reverses_entry_id`, which is how a second
/// attempt is refused: one mistake has exactly one correction, or the books would drift from the truth by the same
/// amount twice.
pub fn reverse_entry<G: Graph + ?Sized>(
    graph: &G,
    scope: &BookScope,
    entry_id: &str,
    corrected: Option<&str>,
) -> Result<Value, StoreError> {
    let held = recorded(graph, scope)?;
    let Some(original) = held
        .iter()
        .find(|entry| field(entry, "id") == entry_id)
        .cloned()
    else {
        if Records::new(graph, JOURNAL_DRAFT)
            .get(scope, entry_id)
            .is_ok()
        {
            return Err(refused(
                "That entry is a draft: a draft is edited or thrown away, not reversed.",
            ));
        }
        return Err(refused(&format!(
            "No posted journal entry {entry_id} in this Book."
        )));
    };

    if let Some(already) = held
        .iter()
        .find(|entry| field(entry, "reverses_entry_id") == entry_id)
    {
        return Err(refused(&format!(
            "That entry has already been reversed by {}. A correction is made once; reversing it again would count the same mistake twice.",
            field(already, "id")
        )));
    }

    write_reversal(graph, scope, &original, corrected, None)
}

/// Write the exact mirror of a scoped journal entry with its optional posting receipt.
pub(crate) fn write_reversal<G: Graph + ?Sized>(
    graph: &G,
    scope: &BookScope,
    original: &Value,
    corrected: Option<&str>,
    receipt: Option<vimbai_store::PostingReceipt>,
) -> Result<Value, StoreError> {
    let posting = reversal_posting(original, corrected)?;
    write_posting(graph, scope, &posting, None, Some(original), receipt, None)
}

/// Exact, verified original and complete inverse posting prepared by accounting.
pub struct PreparedReversal {
    target: JournalReversalTarget,
    original: Value,
    posting: Value,
    debit_total: Money,
}

impl PreparedReversal {
    pub fn target(&self) -> &JournalReversalTarget {
        &self.target
    }

    pub fn posting(&self) -> &Value {
        &self.posting
    }

    /// The verified entry this reversal takes back, with its lines.
    pub fn original(&self) -> &Value {
        &self.original
    }

    pub fn debit_total(&self) -> &Money {
        &self.debit_total
    }
}

pub fn prepare_protected_reversal<G: Graph + ?Sized>(
    graph: &G,
    scope: &BookScope,
    entry_id: &str,
    corrected: Option<&str>,
) -> Result<PreparedReversal, StoreError> {
    let mut original =
        Records::new(graph, JOURNAL_ENTRY).get_with_children(scope, entry_id, JOURNAL_LINE)?;
    let mut lines = entry_lines(&original);
    if lines
        .iter()
        .any(|line| !line["debit"].is_string() || !line["credit"].is_string())
    {
        return Err(StoreError::Conflict(
            "original journal requires exact amount verification".into(),
        ));
    }
    lines.sort_by_key(|line| line["line_no"].as_u64());
    original["lines"] = json!(lines);
    let stamp = if is_format_one(&original) {
        stamp_stored(field(&original, "prev_hash"), &original).map_err(|error| error.to_string())
    } else {
        compute_entry_hash(
            field(&original, "prev_hash"),
            &entry_payload(entry_id, &original),
        )
    }
    .map_err(|_| StoreError::Conflict("original journal cannot be verified for reversal".into()))?;
    if stamp != field(&original, "entry_hash") {
        return Err(StoreError::Conflict(
            "original journal cannot be verified for reversal".into(),
        ));
    }

    let target = JournalReversalTarget::from_verified_entry(&original)?;
    let posting = reversal_posting(&original, corrected)?;
    if super::periods::month_of(field(&posting, "entry_date")).is_none() {
        return Err(refused(
            "a protected reversal requires a valid accounting date",
        ));
    }
    let debit_total = protected_journal_amount(&posting)?;
    Ok(PreparedReversal {
        target,
        original,
        posting,
        debit_total,
    })
}

pub fn commit_protected_reversal<G: Graph + ?Sized>(
    graph: &G,
    scope: &BookScope,
    reversal: &PreparedReversal,
    security: &JournalSecurityGuard,
) -> Result<Value, StoreError> {
    let posting = reversal.posting();
    let target = reversal.target();
    security.require_command(scope, &target.canonical(posting)?)?;
    if let Some(previous) = recover_protected_entry(graph, scope, security)? {
        return Ok(previous);
    }
    let result = write_posting(
        graph,
        scope,
        posting,
        None,
        Some(reversal.original()),
        None,
        Some(security),
    );
    if matches!(
        &result,
        Err(StoreError::Conflict(_) | StoreError::Invalid(_))
    ) {
        // A concurrent identical request can consume the original reference before this write starts.
        if let Some(previous) = recover_protected_entry(graph, scope, security)? {
            return Ok(previous);
        }
    }
    result
}

fn reversal_posting(original: &Value, corrected: Option<&str>) -> Result<Value, StoreError> {
    if !posted(original) {
        return Err(refused("The original entry must be posted."));
    }

    let lines = entry_lines(original)
        .iter()
        .map(|line| {
            Ok(json!({
                "account_number": field(line, "account_number"),
                "debit": journal_amount(line, "credit")?.to_string(),
                "credit": journal_amount(line, "debit")?.to_string(),
                "description": field(line, "description"),
            }))
        })
        .collect::<Result<Vec<_>, StoreError>>()?;

    let description = field(original, "description");
    let reference = field(original, "reference_number");
    let mut posting = json!({
        "entry_date": corrected
            .map(str::to_owned)
            .filter(|date| !date.is_empty())
            .unwrap_or_else(|| field(original, "entry_date").to_string()),
        "description": if description.is_empty() {
            "Reversal".to_string()
        } else {
            format!("Reversal of {description}")
        },
        // suffixed so the correction cannot collide with the reference the original took; the uniqueness rule only
        // sees the same reference twice within one source module, and this is a different string
        "reference_number": if reference.is_empty() {
            String::new()
        } else {
            format!("{reference}-R")
        },
        // taking back the closing of a year is no more trading than closing it was
        "source_module": if trading(original) { "Manual" } else { CLOSING_ENTRY_MODULE },
        "status": "posted",
        "lines": lines,
    });
    // a reversal is in the money of the entry it takes back, so the two always come to nothing; an entry that said its money says it
    // again here
    let kept_in = field(original, RECORDED_IN);
    if !kept_in.is_empty() {
        posting[RECORDED_IN] = json!(kept_in);
    }
    Ok(posting)
}

/// `DELETE /journal-entries/{id}`: a draft can go, a posted entry cannot.
pub fn delete_entry<G: Graph + ?Sized>(
    graph: &G,
    scope: &BookScope,
    entry_id: &str,
) -> Result<Value, StoreError> {
    let existing = match Records::new(graph, JOURNAL_ENTRY).get(scope, entry_id) {
        Ok(entry) => entry,
        Err(_) => {
            // throwing a note away touches no stamp and no link, because a note was never in the chain
            if find_draft(graph, scope, entry_id)?.is_none() {
                return Err(refused(&format!(
                    "No journal entry {entry_id} in this Book."
                )));
            }
            Records::new(graph, JOURNAL_DRAFT).delete(scope, entry_id)?;
            return Ok(json!({ "ok": true }));
        }
    };
    if field(&existing, "status") == "posted" {
        return Err(refused(
            "A posted journal entry cannot be deleted; correct it with a reversing entry.",
        ));
    }
    Records::new(graph, JOURNAL_ENTRY).delete(scope, entry_id)?;
    Ok(json!({ "ok": true }))
}

/// Check the stamp on one stored journal entry, including the historical payload format.
pub(crate) fn journal_stamp_matches(entry: &Value) -> bool {
    let id = field(entry, "id");
    let stamp = field(entry, "entry_hash");
    let predecessor = field(entry, "prev_hash");
    if id.is_empty() || stamp.is_empty() {
        return false;
    }
    let predecessor = if predecessor.is_empty() {
        GENESIS_HASH
    } else {
        predecessor
    };
    if is_format_one(entry) {
        return stamp_stored(predecessor, entry).is_ok_and(|hash| hash == stamp);
    }
    let matches =
        |payload: &Value| compute_entry_hash(predecessor, payload).is_ok_and(|hash| hash == stamp);
    matches(&entry_payload(id, entry)) || matches(&legacy_payload(id, entry))
}

/// `GET /ledger/integrity`: walks the chain and reports every entry.
///
/// Each entry is judged under the rule it was written with: the exact decimal payload first, then the
/// older floating-point payload. The whole chain is then walked in order, so a link broken between two
/// entries is still seen.
pub fn verify_chain<G: Graph + ?Sized>(graph: &G, scope: &BookScope) -> Result<Value, StoreError> {
    Ok(verify_journal_snapshot(recorded(graph, scope)?))
}

/// Check the chain over one complete, already-authorised journal snapshot.
pub fn verify_journal_snapshot(entries: Vec<Value>) -> Value {
    verify_journal_snapshot_at(entries, None).0
}

/// Return a prefix head only if the complete journal passes the existing chain verifier.
pub fn verify_journal_snapshot_at(
    entries: Vec<Value>,
    prefix_count: Option<usize>,
) -> (Value, Option<String>) {
    let chain = in_chain_order(entries);
    let mut digests = Vec::new();
    let mut legacy_stamped = Vec::new();

    for entry in &chain {
        let entry_id = field(entry, "id").to_string();
        let stored_hash = field(entry, "entry_hash").to_string();
        let prev_hash = {
            let stored = field(entry, "prev_hash");
            if stored.is_empty() {
                GENESIS_HASH.to_string()
            } else {
                stored.to_string()
            }
        };
        let matches = |payload: &Value| {
            compute_entry_hash(&prev_hash, payload)
                .map(|computed| computed == stored_hash)
                .unwrap_or(false)
        };

        let exact = if is_format_one(entry) {
            // committed under format 1: the kernel stamps the stored facts themselves
            entry.clone()
        } else {
            entry_payload(&entry_id, entry)
        };
        let payload = if is_format_one(entry) || matches(&exact) {
            exact
        } else {
            let older = legacy_payload(&entry_id, entry);
            if matches(&older) {
                legacy_stamped.push(entry_id.clone());
            }
            older
        };

        digests.push(EntryDigest {
            entry_id,
            payload: payload.as_object().cloned().unwrap_or_default(),
            prev_hash,
            stored_hash: Some(stored_hash),
        });
    }

    let report = chain_state_from_digests(&digests);
    let prefix_head = if report.valid && report.entries_checked == chain.len() {
        prefix_count.and_then(|count| {
            if count == 0 {
                Some(GENESIS_HASH.to_owned())
            } else {
                chain
                    .get(count - 1)
                    .map(|entry| field(entry, "entry_hash").to_owned())
            }
        })
    } else {
        None
    };
    (
        json!({
            "valid": report.valid,
            "entries_checked": report.entries_checked,
            "head_hash": report.head_hash,
            "errors": report.errors,
            // entries intact but stamped under the older rendering; they verify, they are just older
            "legacy_stamped": legacy_stamped,
        }),
        prefix_head,
    )
}

// --- reports over the journal ---

/// `GET /ledgers/{account}`: the account's movements with a running balance.
pub fn ledger_report<G: Graph + ?Sized>(
    graph: &G,
    scope: &BookScope,
    account_number: &str,
    query: &Value,
) -> Result<Value, StoreError> {
    let account = require_account(graph, scope, account_number)?;
    let all = entries(graph, scope)?;
    let report = account_ledger(
        &account,
        &all,
        optional(query, "start_date").as_deref(),
        optional(query, "end_date").as_deref(),
    )?;
    Ok(report.0)
}

/// One account over one window: what it opened on, everything that moved it, and what it closed on.
///
/// This is the whole of a ledger report, and the general ledger is this same answer for every account in the Book, so
/// the two cannot disagree about what an account did: `GET /ledgers/{number}` answers one of these and
/// Reports that can be computed from one consistent chart and journal snapshot.
#[derive(Clone, Copy)]
pub enum SnapshotReport {
    AccountLedger,
    AccountPeriodActivity,
    AccountPostings,
    GeneralLedger,
    TrialBalance,
    IncomeStatement,
    BalanceSheet,
    CashFlow,
}

impl SnapshotReport {
    pub fn operation(self) -> &'static str {
        match self {
            Self::AccountLedger => vimbai_store::protected_reporting::ACCOUNT_LEDGER,
            Self::AccountPeriodActivity => {
                vimbai_store::protected_reporting::ACCOUNT_PERIOD_ACTIVITY
            }
            Self::AccountPostings => vimbai_store::protected_reporting::ACCOUNT_POSTINGS,
            Self::GeneralLedger => "general-ledger",
            Self::TrialBalance => "trial-balance",
            Self::IncomeStatement => "income-statement",
            Self::BalanceSheet => "balance-sheet",
            Self::CashFlow => vimbai_store::protected_reporting::CASH_FLOW,
        }
    }

    pub fn calculate(
        self,
        chart: &[Value],
        journals: &[Value],
        cash_accounts: &[Value],
        query: &Value,
    ) -> Result<Value, StoreError> {
        for journal in journals {
            validated_lines(journal).map_err(|_| {
                StoreError::Conflict("report snapshot contains an invalid posted journal".into())
            })?;
        }
        match self {
            Self::AccountLedger => account_ledger(
                snapshot_account(chart, query)?,
                journals,
                optional(query, "start_date").as_deref(),
                optional(query, "end_date").as_deref(),
            )
            .map(|report| report.0),
            Self::AccountPeriodActivity => {
                period_activity_from(snapshot_account(chart, query)?, journals, query)
            }
            Self::AccountPostings => account_posting_page(
                journals,
                field(snapshot_account(chart, query)?, "account_number"),
                query,
            ),
            Self::GeneralLedger => {
                let number = optional(query, "account_number");
                let chart = match number {
                    Some(number) => std::slice::from_ref(
                        chart
                            .iter()
                            .find(|account| field(account, "account_number") == number)
                            .ok_or(StoreError::NotFound)?,
                    ),
                    None => chart,
                };
                general_ledger_from(chart, journals, query)
            }
            Self::TrialBalance => trial_balance_from(chart, journals, query),
            Self::IncomeStatement => income_statement_from(chart, journals, query),
            Self::BalanceSheet => balance_sheet_from(chart, journals, query, None),
            Self::CashFlow => cash_flow_from(chart, journals, cash_accounts, query),
        }
    }
}

fn snapshot_account<'a>(chart: &'a [Value], query: &Value) -> Result<&'a Value, StoreError> {
    let number = field(query, "account_number");
    chart
        .iter()
        .find(|row| field(row, "account_number") == number)
        .ok_or(StoreError::NotFound)
}

/// `GET /general-ledger/` answers them all. The two totals come back beside the report so a caller summing the Book does
/// not have to read them back out of the wire form it just wrote.
fn account_ledger(
    account: &Value,
    all: &[Value],
    from: Option<&str>,
    until: Option<&str>,
) -> Result<(Value, Money, Money), StoreError> {
    let number = field(account, "account_number").to_string();
    let debit_normal = field(account, "normal_balance") == "debit";

    // everything before the window opens it
    let opening_rows = before(all, &number, from)?;
    let (opening_debit, opening_credit) = totals(&opening_rows);
    let opening = balance_of(account, &opening_debit, &opening_credit);

    let mut running = opening.clone();
    let mut moved_debit = zero();
    let mut moved_credit = zero();
    let mut activity = zero();
    let mut rows = Vec::new();
    for entry in within(all, from, until) {
        for line in entry_lines(&entry) {
            if field(&line, "account_number") != number {
                continue;
            }
            let debit = journal_amount(&line, "debit")?;
            let credit = journal_amount(&line, "credit")?;
            moved_debit = moved_debit.plus(&debit);
            moved_credit = moved_credit.plus(&credit);
            let moved = if debit_normal {
                debit.minus(&credit)
            } else {
                credit.minus(&debit)
            };
            running = running.plus(&moved);
            if trading(&entry) {
                activity = activity.plus(&moved);
            }
            rows.push(json!({
                "entry_id": field(&entry, "id"),
                "entry_date": field(&entry, "entry_date"),
                "description": field(&entry, "description"),
                "debit": wire(&debit),
                "credit": wire(&credit),
                "balance": wire(&running),
                "source_module": field(&entry, "source_module"),
            }));
        }
    }

    // the closing balance is the account's balance as of the window's end, which is the running one
    // when the window has no end
    let end_balance = match until {
        Some(bound) => {
            let rows = movements(all, &number, None, Some(bound))?;
            let (debit, credit) = totals(&rows);
            balance_of(account, &debit, &credit)
        }
        None => running.clone(),
    };

    let report = json!({
        "account_number": number,
        "account_name": field(account, "name"),
        // the type is what a person reads above the rows: a ledger screen that only knows the normal side
        // still has to say whether the account it opened is an asset, a liability or revenue
        "account_type": field(account, "account_type"),
        "normal_balance": field(account, "normal_balance"),
        "start_balance": wire(&opening),
        // what moved the account inside the window, which is what makes the opening and closing figures reconcile
        "total_debit": wire(&moved_debit),
        "total_credit": wire(&moved_credit),
        // what the business did here, on the account's own side: the same figure as `posted_activity`, so a budget is
        // compared with what was spent and not with a year being closed
        "activity": wire(&activity),
        "entries": rows,
        "end_balance": wire(&end_balance),
    });
    Ok((report, moved_debit, moved_credit))
}

/// `GET /general-ledger/`: every account's movements over one window, in one report.
///
/// The general ledger is the book itself: each account with what it opened on, what moved it, and what it closed on.
/// `account_number` narrows it to one account for a caller that would rather page than carry the Book, and an account
/// that is not in the chart is refused rather than answered with an empty report, so a mistyped number cannot be read as
/// an account that did nothing. Drafts are left out, exactly as they are everywhere else: a report of what the Book holds
/// is a report of what has been posted.
pub fn general_ledger<G: Graph + ?Sized>(
    graph: &G,
    scope: &BookScope,
    query: &Value,
) -> Result<Value, StoreError> {
    let all = entries(graph, scope)?;
    let chart = match optional(query, "account_number") {
        Some(number) => vec![require_account(graph, scope, &number)?],
        None => accounts(graph, scope)?,
    };

    general_ledger_from(&chart, &all, query)
}

fn general_ledger_from(chart: &[Value], all: &[Value], query: &Value) -> Result<Value, StoreError> {
    let from = optional(query, "start_date");
    let until = optional(query, "end_date");
    let mut accounts_held = Vec::new();
    let mut total_debit = zero();
    let mut total_credit = zero();
    let mut movements = 0usize;
    for account in chart {
        let (report, debit, credit) =
            account_ledger(account, all, from.as_deref(), until.as_deref())?;
        total_debit = total_debit.plus(&debit);
        total_credit = total_credit.plus(&credit);
        movements += report
            .get("entries")
            .and_then(Value::as_array)
            .map(Vec::len)
            .unwrap_or(0);
        accounts_held.push(report);
    }

    Ok(json!({
        "start_date": from.unwrap_or_default(),
        "end_date": until.unwrap_or_default(),
        "accounts": accounts_held,
        "account_count": accounts_held.len(),
        "movement_count": movements,
        // the proof a general ledger has to carry: over the window, what was debited is what was credited
        "total_debit": wire(&total_debit),
        "total_credit": wire(&total_credit),
        "is_balanced": total_debit == total_credit,
    }))
}

/// Movements strictly before a business date, which is what opens a window.
///
/// A window with no start has nothing before it: the report runs from the Book's first entry, so the account opens on
/// nothing. Reading the whole history as an opening balance and then walking it again counted every movement twice, which
/// is what a ledger with no start date used to answer.
fn before(
    entries: &[Value],
    account_number: &str,
    bound: Option<&str>,
) -> Result<Vec<(Money, Money)>, StoreError> {
    let Some(bound) = bound else {
        return Ok(Vec::new());
    };
    let mut rows = Vec::new();
    for entry in entries.iter().filter(|entry| posted(entry)) {
        if dated_on_or_after(entry, bound) {
            continue;
        }
        for line in entry_lines(entry) {
            if field(&line, "account_number") != account_number {
                continue;
            }
            rows.push((
                money_or_nothing(&line, "debit")?,
                money_or_nothing(&line, "credit")?,
            ));
        }
    }
    Ok(rows)
}

/// Posted entries inside a window, oldest first.
fn within(entries: &[Value], from: Option<&str>, until: Option<&str>) -> Vec<Value> {
    let mut rows: Vec<Value> = entries
        .iter()
        .filter(|entry| posted(entry))
        .filter(|entry| from.map(|b| dated_on_or_after(entry, b)).unwrap_or(true))
        .filter(|entry| until.map(|b| dated_on_or_before(entry, b)).unwrap_or(true))
        .cloned()
        .collect();
    rows.sort_by(|one, two| {
        field(one, "entry_date")
            .cmp(field(two, "entry_date"))
            .then(field(one, "created_at").cmp(field(two, "created_at")))
    });
    rows
}

/// `GET /trial-balance/`: every account's balance, placed in the column its side calls for.
pub fn trial_balance<G: Graph + ?Sized>(
    graph: &G,
    scope: &BookScope,
    query: &Value,
) -> Result<Value, StoreError> {
    let all = entries(graph, scope)?;
    trial_balance_from(&accounts(graph, scope)?, &all, query)
}

fn trial_balance_from(chart: &[Value], all: &[Value], query: &Value) -> Result<Value, StoreError> {
    let as_of = optional(query, "as_of_date");
    let mut rows = Vec::new();
    let mut total_debits = zero();
    let mut total_credits = zero();

    for account in chart {
        let number = field(account, "account_number").to_string();
        let window = movements(all, &number, None, as_of.as_deref())?;
        let (debit, credit) = totals(&window);
        let balance = balance_of(account, &debit, &credit);

        // a balance running against the account's normal side belongs in the other column
        let debit_normal = field(account, "normal_balance") == "debit";
        let non_negative = balance >= zero();
        let magnitude = if non_negative {
            balance.clone()
        } else {
            zero().minus(&balance)
        };
        let (in_debit, in_credit) = match (debit_normal, non_negative) {
            (true, true) => (balance.clone(), zero()),
            // a debit account carrying a credit balance, or the reverse of it
            (true, false) => (zero(), magnitude),
            (false, true) => (zero(), balance.clone()),
            (false, false) => (magnitude, zero()),
        };

        total_debits = total_debits.plus(&in_debit);
        total_credits = total_credits.plus(&in_credit);
        rows.push(json!({
            "account_number": number,
            "account_name": field(account, "name"),
            "account_type": field(account, "account_type"),
            "debit": wire(&in_debit),
            "credit": wire(&in_credit),
        }));
    }

    Ok(json!({
        "report_date": as_of.unwrap_or_default(),
        "accounts": rows,
        "total_debits": wire(&total_debits),
        "total_credits": wire(&total_credits),
        "is_balanced": total_debits == total_credits,
    }))
}

fn accounts_of_type<'a>(rows: &'a [Value], account_type: &str) -> Vec<&'a Value> {
    rows.iter()
        .filter(|row| field(row, "account_type") == account_type)
        .collect()
}

/// `GET /income-statement/`: the period's revenue and expense activity.
pub fn income_statement<G: Graph + ?Sized>(
    graph: &G,
    scope: &BookScope,
    query: &Value,
) -> Result<Value, StoreError> {
    let _ = optional(query, "start_date").ok_or_else(|| refused("start_date is required"))?;
    let _ = optional(query, "end_date").ok_or_else(|| refused("end_date is required"))?;
    let all = entries(graph, scope)?;
    income_statement_from(&accounts(graph, scope)?, &all, query)
}

fn income_statement_from(
    chart: &[Value],
    all: &[Value],
    query: &Value,
) -> Result<Value, StoreError> {
    let from = optional(query, "start_date").ok_or_else(|| refused("start_date is required"))?;
    let until = optional(query, "end_date").ok_or_else(|| refused("end_date is required"))?;
    // the ledger's services add it up, so the profit is the entries' profit: an account whose period ran against its
    // usual side, such as a month whose refunds were more than its sales, is shown with a negative figure, not left out
    let ledger = vimbai_ledger_services::statements::Ledger::read(chart, all)?;
    Ok(ledger.profit_and_loss(&from, &until).to_json())
}

/// `GET /balance-sheet/`: every asset, liability and equity account as of a date.
pub fn balance_sheet<G: Graph + ?Sized>(
    graph: &G,
    scope: &BookScope,
    query: &Value,
) -> Result<Value, StoreError> {
    let as_of = optional(query, "as_of_date").ok_or_else(|| refused("as_of_date is required"))?;
    let began = first_day_of_year(graph, scope, &as_of)?;
    let all = entries(graph, scope)?;
    balance_sheet_from(&accounts(graph, scope)?, &all, query, began.as_deref())
}

/// `began` is the first day of the financial year. Without it, profit of several years cannot be told apart and is shown as one figure.
fn balance_sheet_from(
    chart: &[Value],
    all: &[Value],
    query: &Value,
    began: Option<&str>,
) -> Result<Value, StoreError> {
    let as_of = optional(query, "as_of_date").ok_or_else(|| refused("as_of_date is required"))?;

    let lines = |account_type: &str| -> Result<(Vec<Value>, Money), StoreError> {
        let mut rows = Vec::new();
        let mut total = zero();
        for account in accounts_of_type(chart, account_type) {
            let number = field(account, "account_number").to_string();
            let window = movements(all, &number, None, Some(&as_of))?;
            let (debit, credit) = totals(&window);
            let balance = balance_of(account, &debit, &credit);
            // An account whose nature is to carry a credit balance inside a class that carries debits - accumulated
            // depreciation against what it has written down - reduces that class rather than adding to it. Shown as it
            // stands, it would inflate the assets by twice the wear and leave the sheet unable to balance.
            let carried = if field(account, "normal_balance") == "credit"
                && account_type != "liability"
                && account_type != "equity"
            {
                zero().minus(&balance)
            } else {
                balance
            };
            total = total.plus(&carried);
            rows.push(json!({"category": field(account, "name"), "amount": wire(&carried)}));
        }
        Ok((rows, total))
    };

    let (assets, total_assets) = lines("asset")?;
    let (liabilities, total_liabilities) = lines("liability")?;
    let (mut equity, mut total_equity) = lines("equity")?;

    // The year's profit belongs to the owners until the year is closed: it is what is left of what the Book earned after
    // what it used up. Without it a sheet in the middle of a year states the owners' stake as it stood at the last
    // close, and the two sides disagree by exactly the profit - a balance sheet that does not balance.
    let earned = |account_type: &str, from: Option<&str>| -> Result<Money, StoreError> {
        // what closed an earlier year is dated in this one, and it is not what this one earned
        let counted: Vec<&Value> = all
            .iter()
            .filter(|entry| from.is_none() || trading(entry))
            .collect();
        let mut total = zero();
        for account in accounts_of_type(chart, account_type) {
            let number = field(account, "account_number").to_string();
            let window = movements(counted.iter().copied(), &number, from, Some(&as_of))?;
            let (debit, credit) = totals(&window);
            total = total.plus(&balance_of(account, &debit, &credit));
        }
        Ok(total)
    };
    let profit_from = |from: Option<&str>| -> Result<Money, StoreError> {
        Ok(earned("revenue", from)?.minus(&earned("expense", from)?))
    };
    let profit = profit_from(None)?;
    let parts = match began {
        Some(began) => {
            let this_year = profit_from(Some(began))?;
            vec![
                (
                    "Profit of earlier years not closed yet",
                    profit.minus(&this_year),
                ),
                ("Profit so far this year", this_year),
            ]
        }
        None => vec![("Profit not closed yet", profit.clone())],
    };
    for (category, amount) in parts {
        if !amount.is_zero() {
            equity.push(json!({"category": category, "amount": wire(&amount)}));
        }
    }
    total_equity = total_equity.plus(&profit);

    Ok(json!({
        "as_of_date": as_of,
        "assets": assets,
        "liabilities": liabilities,
        "equity": equity,
        "total_assets": wire(&total_assets),
        "total_liabilities": wire(&total_liabilities),
        "total_equity": wire(&total_equity),
        "total_liabilities_equity": wire(&total_liabilities.plus(&total_equity)),
    }))
}

/// `GET /cash-flow/`: where the money moved, read from the posted ledger.
///
/// A cash flow statement is not a second set of books: it is the same entries looked at from the cash side. So this
/// reads posted entries only, exactly like the trial balance, the income statement and the balance sheet, and it takes
/// the set of cash accounts from the cash book - each cash or bank account names the chart account it is kept against -
/// rather than guessing from an account number.
///
/// Each entry is classified by what the money moved against, and the classification needs no allocation. An entry
/// balances, so the cash it moved is exactly the negative of everything else it moved; grouping those other lines by
/// their account's type gives each class its share to the last digit, with nothing left over:
///
/// * revenue and expense accounts are operating - trading - and so are the working-capital accounts, found by their
///   purpose: money from customers, for stock, to suppliers, staff and the tax office (`WORKING_CAPITAL_ROLES`);
/// * other asset accounts are investing - buying or selling what the business uses;
/// * liability and equity accounts are financing - borrowing, repaying, and what the owners put in or took out.
///
/// An account type outside those five is not swept into operating quietly: it is counted as unclassified so a chart
/// carrying something unusual says so instead of hiding it.
///
/// Opening cash is the ledger's own cash movement before the period, so opening plus the period's movement is closing
/// by construction and a statement can never disagree with itself. The cash book's own total is reported beside it,
/// because the two are kept by different rules (a cash book account can be opened with a balance that was never an
/// entry) and a person should be told when they differ rather than shown one and left to assume.
/// The purposes whose balances are the business's working capital: what customers owe, the stock, what was paid ahead,
/// what is owed to suppliers, staff and the tax office. Money moving through them is operating, not investing or
/// financing, though they sit among the assets and liabilities.
const WORKING_CAPITAL_ROLES: [&str; 10] = [
    "receivable",
    "doubtful_allowance",
    "inventory",
    "prepaid",
    "payable",
    "accrued",
    "tax_payable",
    "net_pay_payable",
    "statutory_payable",
    "suspense",
];

/// One class of a cash flow statement: its heading, the counterpart accounts that actually moved money through cash,
/// and how many accounts in that class moved nothing (a count, never a row of zeros).
struct FlowClass<'a> {
    title: &'a str,
    sources: Vec<(String, Money)>,
    quiet: usize,
}

impl<'a> FlowClass<'a> {
    fn new(title: &'a str) -> Self {
        Self {
            title,
            sources: Vec::new(),
            quiet: 0,
        }
    }
}

pub fn cash_flow<G: Graph + ?Sized>(
    graph: &G,
    scope: &BookScope,
    query: &Value,
) -> Result<Value, StoreError> {
    let _ = optional(query, "start_date").ok_or_else(|| refused("start_date is required"))?;
    let _ = optional(query, "end_date").ok_or_else(|| refused("end_date is required"))?;
    let cash_accounts = Records::new(graph, CASH_BANK_ACCOUNT).list(scope, 1000)?;
    let cash_accounts = crate::foreign_currency::functional_currency::marked(
        graph,
        scope,
        cash_accounts,
        &[("current_balance", "balance_currency")],
    )?;
    let mut cash_accounts = cash_accounts;
    let cash_book_kept = cash_accounts.iter().any(|row| flag(row, "is_active"));
    if !cash_book_kept {
        // no cash book yet: the chart's own money accounts, found by purpose, are where the money moved
        cash_accounts = money_accounts_of_chart(graph, scope)?
            .into_iter()
            .map(|(number, name)| json!({"account_code": number, "account_name": name, "is_active": true}))
            .collect();
    }
    if cash_accounts.is_empty() {
        return Err(no_cash_account());
    }
    let all = entries(graph, scope)?;
    let chart = accounts(graph, scope)?;
    let mut statement = cash_flow_from(&chart, &all, &cash_accounts, query)?;
    if !cash_book_kept {
        // there is no second record of the money to compare with, so nothing disagrees
        statement["cash_book_kept"] = json!(false);
        statement["cash_book_total"] = statement["closing_cash"].clone();
        statement["agrees_with_cash_book"] = json!(true);
    } else {
        statement["cash_book_kept"] = json!(true);
    }
    Ok(statement)
}

/// The accounts a Book's chart keeps for money, by their purpose (`cash` and `bank`), with their names.
pub fn money_accounts_of_chart<G: Graph + ?Sized>(
    graph: &G,
    scope: &BookScope,
) -> Result<Vec<(String, String)>, StoreError> {
    Ok(accounts(graph, scope)?
        .iter()
        .filter(|account| matches!(field(account, "role"), "cash" | "bank"))
        .filter(|account| !flag(account, "is_header"))
        .map(|account| {
            (
                field(account, "account_number").to_string(),
                field(account, "name").to_string(),
            )
        })
        .filter(|(number, _)| !number.is_empty())
        .collect())
}

fn no_cash_account() -> StoreError {
    refused("no cash or bank account is recorded, so there is no cash movement to report")
}

fn cash_flow_from(
    chart: &[Value],
    all: &[Value],
    cash_rows: &[Value],
    query: &Value,
) -> Result<Value, StoreError> {
    let from = optional(query, "start_date").ok_or_else(|| refused("start_date is required"))?;
    let until = optional(query, "end_date").ok_or_else(|| refused("end_date is required"))?;

    // which chart accounts are cash: the cash book's own answer, not a guess at the numbering
    let cash_accounts: Vec<(String, String)> = cash_rows
        .iter()
        .filter(|row| flag(row, "is_active"))
        .map(|row| {
            (
                field(row, "account_code").to_string(),
                field(row, "account_name").to_string(),
            )
        })
        .collect();
    if cash_accounts.is_empty() {
        return Err(no_cash_account());
    }
    let is_cash = |number: &str| cash_accounts.iter().any(|(code, _)| code == number);

    let kind_of = |number: &str| -> String {
        chart
            .iter()
            .find(|account| field(account, "account_number") == number)
            .map(|account| field(account, "account_type").to_string())
            .unwrap_or_default()
    };
    let role_of = |number: &str| -> String {
        chart
            .iter()
            .find(|account| field(account, "account_number") == number)
            .map(|account| field(account, "role").to_string())
            .unwrap_or_default()
    };
    let name_of = |number: &str| -> String {
        chart
            .iter()
            .find(|account| field(account, "account_number") == number)
            .map(|account| field(account, "name").to_string())
            .unwrap_or_else(|| number.to_string())
    };

    // where each class's money came from, kept per counterpart account so a person reads sources, not totals
    let mut classes = vec![
        FlowClass::new("Operating"),
        FlowClass::new("Investing"),
        FlowClass::new("Financing"),
    ];
    let mut unclassified = 0usize;
    let mut movement = zero();
    let mut opening = zero();

    for entry in all.iter().filter(|entry| posted(entry)) {
        let mut cash_here = zero();
        let mut by_class: Vec<Vec<(String, Money)>> = vec![Vec::new(), Vec::new(), Vec::new()];
        let mut odd_here = 0usize;
        for line in entry_lines(entry) {
            let number = field(&line, "account_number").to_string();
            let debit = money_or_nothing(&line, "debit")?;
            let credit = money_or_nothing(&line, "credit")?;
            let signed = debit.minus(&credit);
            if is_cash(&number) {
                cash_here = cash_here.plus(&signed);
                continue;
            }
            if is_zero(&signed) {
                continue;
            }
            let slot = if WORKING_CAPITAL_ROLES.contains(&role_of(&number).as_str()) {
                // money from customers and to suppliers, staff and the tax office is trading, whichever side of the
                // balance sheet the debt sat on (IAS 7.14)
                Some(0usize)
            } else {
                match kind_of(&number).as_str() {
                    "revenue" | "expense" => Some(0usize),
                    "asset" => Some(1),
                    "liability" | "equity" => Some(2),
                    _ => None,
                }
            };
            match slot {
                Some(index) => by_class[index].push((name_of(&number), signed.negate())),
                None => odd_here += 1,
            }
        }
        if is_zero(&cash_here) {
            continue;
        }
        if !dated_on_or_before(entry, &until) {
            // later than the period: not this statement's business at all
            continue;
        }
        if !dated_on_or_after(entry, &from) {
            // everything before the period is what the business held when it opened
            opening = opening.plus(&cash_here);
            continue;
        }
        movement = movement.plus(&cash_here);
        unclassified += odd_here;
        for (index, class) in classes.iter_mut().enumerate() {
            for (name, amount) in by_class[index].drain(..) {
                if is_zero(&amount) {
                    class.quiet += 1;
                    continue;
                }
                match class.sources.iter_mut().find(|(known, _)| *known == name) {
                    Some((_, running)) => *running = running.plus(&amount),
                    None => class.sources.push((name, amount)),
                }
            }
        }
    }

    let mut sections = Vec::new();
    let mut classified = zero();
    for class in classes {
        let mut rows = class.sources;
        rows.sort_by(|one, two| {
            two.1
                .abs()
                .as_decimal()
                .cmp(one.1.abs().as_decimal())
                .then_with(|| one.0.cmp(&two.0))
        });
        let net = Money::sum(rows.iter().map(|(_, amount)| amount));
        classified = classified.plus(&net);
        sections.push(json!({
            "title": class.title,
            "lines": rows
                .iter()
                .map(|(name, amount)| json!({"description": name, "amount": wire(amount)}))
                .collect::<Vec<_>>(),
            "net": wire(&net),
            "quiet": class.quiet,
        }));
    }

    let cash_book_total = Money::sum(
        cash_rows
            .iter()
            .filter(|row| flag(row, "is_active"))
            .map(|row| money_or_nothing(row, "current_balance"))
            .collect::<Result<Vec<_>, StoreError>>()?
            .iter(),
    );

    Ok(json!({
        "start_date": from,
        "end_date": until,
        "sections": sections,
        "net_change": wire(&movement),
        "opening_cash": wire(&opening),
        "closing_cash": wire(&opening.plus(&movement)),
        "unclassified": unclassified,
        // the classes should add up to the movement: when they do not, something moved cash without a counterpart
        "classified": wire(&classified),
        "cash_accounts": cash_accounts
            .iter()
            .map(|(code, name)| json!({"account_number": code, "name": name}))
            .collect::<Vec<_>>(),
        "cash_book_total": wire(&cash_book_total),
        "agrees_with_cash_book": cash_book_total == opening.plus(&movement),
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use vimbai_store::fake::FakeGraph;

    fn scope() -> BookScope {
        BookScope::new("user-1", "book-1")
    }

    fn account(number: &str, kind: &str, normal: &str) -> Value {
        json!({"id": format!("acct-{number}"), "account_number": number,
               "name": format!("{kind} {number}"), "account_type": kind,
               "normal_balance": normal})
    }

    fn entry(status: &str, lines: Value) -> Value {
        json!({"id": "e-1", "entry_date": "2026-03-15", "status": status,
               "description": "sale", "source_module": "Manual", "created_at": "2026-03-15T10:00:00",
               "lines": lines})
    }

    fn cash_book(graph: &vimbai_store::fake::MemoryGraph, code: &str, name: &str, balance: &str) {
        vimbai_store::Records::new(graph, CASH_BANK_ACCOUNT)
            .create(
                &scope(),
                &json!({"account_code": code, "account_name": name, "account_type": "bank",
                        "current_balance": balance, "opening_balance": balance, "is_active": true}),
            )
            .expect("a cash account");
    }

    fn chart(graph: &vimbai_store::fake::MemoryGraph) {
        for (number, name, kind, normal) in [
            ("1000", "Cash", "asset", "debit"),
            ("1500", "Equipment", "asset", "debit"),
            ("2000", "Loan", "liability", "credit"),
            ("3000", "Owner's stake", "equity", "credit"),
            ("4000", "Sales", "revenue", "credit"),
            ("5000", "Rent", "expense", "debit"),
        ] {
            vimbai_store::Records::new(graph, LEDGER_ACCOUNT)
                .create(
                    &scope(),
                    &json!({"account_number": number, "name": name, "account_type": kind,
                            "normal_balance": normal}),
                )
                .expect("an account");
        }
    }

    fn posted_entry(graph: &vimbai_store::fake::MemoryGraph, date: &str, lines: Value) {
        create_entry(
            graph,
            &scope(),
            &json!({"entry_date": date, "description": "moved", "status": "posted", "lines": lines}),
        )
        .expect("a posted entry");
    }

    fn section<'a>(answer: &'a Value, title: &str) -> &'a Value {
        answer["sections"]
            .as_array()
            .expect("sections")
            .iter()
            .find(|section| section["title"] == title)
            .expect("the section")
    }

    #[test]
    fn an_entry_dated_into_a_closed_month_is_refused_and_the_journal_is_left_alone() {
        use vimbai_store::fake::MemoryGraph;
        let graph = MemoryGraph::new();
        chart(&graph);
        posted_entry(
            &graph,
            "2026-10-20",
            json!([{"account_number": "1000", "debit": "500.00", "credit": "0"},
                   {"account_number": "4000", "debit": "0", "credit": "500.00"}]),
        );
        super::super::periods::close_period(
            &graph,
            &scope(),
            &json!({"period": "2026-10", "closes_on": "2026-11-05"}),
        )
        .expect("October closes");

        // the same trade again, dated inside the month that has been reported on
        let refused = create_entry(
            &graph,
            &scope(),
            &json!({"entry_date": "2026-10-31", "description": "late invoice", "status": "posted",
                    "lines": [{"account_number": "1000", "debit": "90.00", "credit": "0"},
                              {"account_number": "4000", "debit": "0", "credit": "90.00"}]}),
        )
        .expect_err("October is closed");
        let words = refused.to_string();
        assert!(words.contains("2026-10 is closed"), "{words}");

        // nothing was written: the journal still holds the one entry it had
        assert_eq!(entries(&graph, &scope()).expect("journal").len(), 1);

        // a draft is a note rather than a posting, and posting it is refused for the same reason
        let note = create_entry(
            &graph,
            &scope(),
            &json!({"entry_date": "2026-10-31", "description": "late invoice", "status": "draft",
                    "lines": [{"account_number": "1000", "debit": "90.00", "credit": "0"},
                              {"account_number": "4000", "debit": "0", "credit": "90.00"}]}),
        )
        .expect("a note is kept");
        let note_id = field(&note, "id").to_string();
        let refused = post_draft(&graph, &scope(), &note_id).expect_err("and cannot be posted");
        assert!(
            refused.to_string().contains("2026-10 is closed"),
            "{refused}"
        );

        // the same entry dated in the open month goes in
        posted_entry(
            &graph,
            "2026-11-02",
            json!([{"account_number": "1000", "debit": "90.00", "credit": "0"},
                   {"account_number": "4000", "debit": "0", "credit": "90.00"}]),
        );
        assert_eq!(entries(&graph, &scope()).expect("journal").len(), 2);
    }

    #[test]
    fn what_a_period_spent_is_signed_in_each_account_s_own_direction() {
        use vimbai_store::fake::MemoryGraph;
        let graph = MemoryGraph::new();
        chart(&graph);
        // a sale: cash up, sales up
        posted_entry(
            &graph,
            "2026-03-10",
            json!([{"account_number": "1000", "debit": "500.00", "credit": "0"},
                   {"account_number": "4000", "debit": "0", "credit": "500.00"}]),
        );
        // rent paid: expense up, cash down
        posted_entry(
            &graph,
            "2026-03-12",
            json!([{"account_number": "5000", "debit": "300.00", "credit": "0"},
                   {"account_number": "1000", "debit": "0", "credit": "300.00"}]),
        );

        let activity =
            posted_activity(&graph, &scope(), "2026-03-01", "2026-03-31").expect("activity");
        // spending is positive on an expense, earning is positive on revenue: neither reads as a minus
        assert_eq!(
            activity.get("5000").map(|m| m.to_fixed(2)),
            Some("300.00".to_string())
        );
        assert_eq!(
            activity.get("4000").map(|m| m.to_fixed(2)),
            Some("500.00".to_string())
        );
        // cash is debit-normal and net down 500 - 300
        assert_eq!(
            activity.get("1000").map(|m| m.to_fixed(2)),
            Some("200.00".to_string())
        );
    }

    #[test]
    fn a_draft_moves_nothing_and_a_date_outside_the_period_is_left_out() {
        use vimbai_store::fake::MemoryGraph;
        let graph = MemoryGraph::new();
        chart(&graph);
        create_entry(
            &graph,
            &scope(),
            &json!({"entry_date": "2026-03-10", "description": "still a draft", "status": "draft",
                    "lines": [{"account_number": "5000", "debit": "900.00", "credit": "0"},
                              {"account_number": "1000", "debit": "0", "credit": "900.00"}]}),
        )
        .expect("a draft");
        posted_entry(
            &graph,
            "2026-04-02",
            json!([{"account_number": "5000", "debit": "50.00", "credit": "0"},
                   {"account_number": "1000", "debit": "0", "credit": "50.00"}]),
        );

        let activity =
            posted_activity(&graph, &scope(), "2026-03-01", "2026-03-31").expect("activity");
        // the draft is not spending, and April's rent is not March's
        assert!(activity.is_empty(), "{activity:?}");
    }

    #[test]
    fn a_sale_is_operating_cash_and_a_loan_is_financing() {
        use vimbai_store::fake::MemoryGraph;
        let graph = MemoryGraph::new();
        chart(&graph);
        cash_book(&graph, "1000", "Bank", "0");
        posted_entry(
            &graph,
            "2026-03-10",
            json!([{"account_number": "1000", "debit": "500.00", "credit": "0"},
                   {"account_number": "4000", "debit": "0", "credit": "500.00"}]),
        );
        posted_entry(
            &graph,
            "2026-03-11",
            json!([{"account_number": "1000", "debit": "2000.00", "credit": "0"},
                   {"account_number": "2000", "debit": "0", "credit": "2000.00"}]),
        );

        let answer = cash_flow(
            &graph,
            &scope(),
            &json!({"start_date": "2026-03-01", "end_date": "2026-03-31"}),
        )
        .expect("a statement");

        assert_eq!(answer["net_change"], "2500.000000");
        assert_eq!(answer["opening_cash"], "0.000000");
        assert_eq!(answer["closing_cash"], "2500.000000");
        assert_eq!(section(&answer, "Operating")["net"], "500.000000");
        assert_eq!(
            section(&answer, "Operating")["lines"][0]["description"],
            "Sales"
        );
        assert_eq!(section(&answer, "Financing")["net"], "2000.000000");
        assert_eq!(section(&answer, "Investing")["net"], "0.000000");
        // the classes account for every cent that moved
        assert_eq!(answer["classified"], answer["net_change"]);
    }

    #[test]
    fn money_out_reduces_the_class_it_came_from() {
        use vimbai_store::fake::MemoryGraph;
        let graph = MemoryGraph::new();
        chart(&graph);
        cash_book(&graph, "1000", "Bank", "0");
        posted_entry(
            &graph,
            "2026-03-12",
            json!([{"account_number": "5000", "debit": "300.00", "credit": "0"},
                   {"account_number": "1000", "debit": "0", "credit": "300.00"}]),
        );

        let answer = cash_flow(
            &graph,
            &scope(),
            &json!({"start_date": "2026-03-01", "end_date": "2026-03-31"}),
        )
        .expect("a statement");

        assert_eq!(answer["net_change"], "-300.000000");
        assert_eq!(section(&answer, "Operating")["net"], "-300.000000");
        assert_eq!(
            section(&answer, "Operating")["lines"][0]["amount"],
            "-300.000000"
        );
    }

    #[test]
    fn buying_equipment_is_investing_not_operating() {
        use vimbai_store::fake::MemoryGraph;
        let graph = MemoryGraph::new();
        chart(&graph);
        cash_book(&graph, "1000", "Bank", "0");
        posted_entry(
            &graph,
            "2026-03-13",
            json!([{"account_number": "1500", "debit": "800.00", "credit": "0"},
                   {"account_number": "1000", "debit": "0", "credit": "800.00"}]),
        );

        let answer = cash_flow(
            &graph,
            &scope(),
            &json!({"start_date": "2026-03-01", "end_date": "2026-03-31"}),
        )
        .expect("a statement");

        assert_eq!(section(&answer, "Investing")["net"], "-800.000000");
        assert_eq!(section(&answer, "Operating")["net"], "0.000000");
    }

    #[test]
    fn what_was_held_before_the_period_is_the_opening_balance() {
        use vimbai_store::fake::MemoryGraph;
        let graph = MemoryGraph::new();
        chart(&graph);
        cash_book(&graph, "1000", "Bank", "0");
        posted_entry(
            &graph,
            "2026-02-20",
            json!([{"account_number": "1000", "debit": "1000.00", "credit": "0"},
                   {"account_number": "3000", "debit": "0", "credit": "1000.00"}]),
        );
        posted_entry(
            &graph,
            "2026-03-05",
            json!([{"account_number": "1000", "debit": "250.00", "credit": "0"},
                   {"account_number": "4000", "debit": "0", "credit": "250.00"}]),
        );
        // later than the period: not this statement's business
        posted_entry(
            &graph,
            "2026-04-05",
            json!([{"account_number": "1000", "debit": "999.00", "credit": "0"},
                   {"account_number": "4000", "debit": "0", "credit": "999.00"}]),
        );

        let answer = cash_flow(
            &graph,
            &scope(),
            &json!({"start_date": "2026-03-01", "end_date": "2026-03-31"}),
        )
        .expect("a statement");

        assert_eq!(answer["opening_cash"], "1000.000000");
        assert_eq!(answer["net_change"], "250.000000");
        assert_eq!(answer["closing_cash"], "1250.000000");
    }

    #[test]
    fn a_draft_moves_no_cash() {
        use vimbai_store::fake::MemoryGraph;
        let graph = MemoryGraph::new();
        chart(&graph);
        cash_book(&graph, "1000", "Bank", "0");
        create_entry(
            &graph,
            &scope(),
            &json!({"entry_date": "2026-03-15", "description": "sale", "status": "draft",
                    "lines": [{"account_number": "1000", "debit": "500.00", "credit": "0"},
                              {"account_number": "4000", "debit": "0", "credit": "500.00"}]}),
        )
        .expect("a draft");

        let answer = cash_flow(
            &graph,
            &scope(),
            &json!({"start_date": "2026-03-01", "end_date": "2026-03-31"}),
        )
        .expect("a statement");

        assert_eq!(answer["net_change"], "0.000000");
        assert_eq!(
            section(&answer, "Operating")["lines"]
                .as_array()
                .expect("lines")
                .len(),
            0
        );
    }

    #[test]
    fn a_book_with_no_cash_account_is_refused_rather_than_shown_as_zero() {
        use vimbai_store::fake::MemoryGraph;
        let graph = MemoryGraph::new();
        chart(&graph);

        let refused = cash_flow(
            &graph,
            &scope(),
            &json!({"start_date": "2026-03-01", "end_date": "2026-03-31"}),
        );
        assert!(
            refused.is_err(),
            "a Book with no cash account has no cash to report"
        );
    }

    #[test]
    fn the_cash_book_is_named_beside_the_statement_and_its_disagreement_is_visible() {
        use vimbai_store::fake::MemoryGraph;
        let graph = MemoryGraph::new();
        chart(&graph);
        // the cash book was opened with a balance that was never an entry
        cash_book(&graph, "1000", "Bank", "1200.00");
        posted_entry(
            &graph,
            "2026-03-05",
            json!([{"account_number": "1000", "debit": "250.00", "credit": "0"},
                   {"account_number": "4000", "debit": "0", "credit": "250.00"}]),
        );

        let answer = cash_flow(
            &graph,
            &scope(),
            &json!({"start_date": "2026-03-01", "end_date": "2026-03-31"}),
        )
        .expect("a statement");

        assert_eq!(answer["closing_cash"], "250.000000");
        assert_eq!(answer["cash_book_total"], "1200.000000");
        assert_eq!(answer["agrees_with_cash_book"], false);
        assert_eq!(answer["cash_accounts"][0]["name"], "Bank");
    }

    #[test]
    fn a_posted_entrys_lines_are_records_of_their_own() {
        use vimbai_store::fake::MemoryGraph;
        let graph = MemoryGraph::new();
        // a chart holding the two accounts the entry moves
        for (number, kind, normal) in [("1000", "asset", "debit"), ("4000", "revenue", "credit")] {
            vimbai_store::Records::new(&graph, LEDGER_ACCOUNT)
                .create(&scope(), &account(number, kind, normal))
                .expect("an account");
        }
        let posted = create_entry(
            &graph,
            &scope(),
            &json!({"entry_date": "2026-03-15", "description": "sale", "status": "posted",
            "lines": [
                {"account_number": "1000", "debit": "250.00", "credit": "0"},
                {"account_number": "4000", "debit": "0", "credit": "250.00"}
            ]}),
        )
        .expect("posted");
        let id = field(&posted, "id").to_string();

        // the lines are their own records, each naming the entry and the side it moves
        let held = graph.held("book-1", "JournalLine");
        assert_eq!(held.len(), 2, "{held:?}");
        assert!(held.iter().all(|line| field(line, "entry_id") == id));
        let debited = held
            .iter()
            .find(|line| field(line, "account_number") == "1000")
            .expect("the asset line");
        assert_eq!(field(debited, "debit"), "250.000000");
        assert_eq!(field(debited, "credit"), "0.000000");
        assert_eq!(debited.get("line_no").and_then(Value::as_i64), Some(1));

        // the entry itself no longer carries the lines as a block: one shape, so the two can never disagree
        let stored = graph.held("book-1", "JournalEntry");
        assert_eq!(stored.len(), 1);
        assert!(
            stored[0].get("lines").is_none(),
            "the entry still carries its lines as a property: {}",
            stored[0]
        );

        // each line is joined to the account it moves, by the side it moves
        let debited_edges = graph.edges("DEBITED");
        let credited_edges = graph.edges("CREDITED");
        assert_eq!(debited_edges.len(), 1, "{debited_edges:?}");
        assert_eq!(credited_edges.len(), 1, "{credited_edges:?}");
        let asset = graph
            .held("book-1", "Account")
            .into_iter()
            .find(|account| field(account, "account_number") == "1000")
            .expect("the asset account");
        assert_eq!(debited_edges[0].to, field(&asset, "id"));
        assert_eq!(debited_edges[0].from, field(debited, "id"));
        // and every line still hangs off its entry
        assert_eq!(graph.edges("HAS_LINE").len(), 2);

        // and reading the entry hands the lines back, assembled from their own records
        let read = get_entry(&graph, &scope(), &id).expect("read back");
        let lines = read["lines"].as_array().expect("lines");
        assert_eq!(lines.len(), 2);
        assert_eq!(field(&lines[0], "account_number"), "1000");
        assert_eq!(field(&lines[1], "account_number"), "4000");
    }

    #[test]
    fn an_accounts_postings_are_found_through_the_ledger_edges() {
        use vimbai_store::fake::MemoryGraph;
        let graph = MemoryGraph::new();
        for (number, kind, normal) in [("1000", "asset", "debit"), ("4000", "revenue", "credit")] {
            vimbai_store::Records::new(&graph, LEDGER_ACCOUNT)
                .create(&scope(), &account(number, kind, normal))
                .expect("an account");
        }
        create_entry(
            &graph,
            &scope(),
            &json!({"entry_date": "2026-03-15", "description": "sale", "status": "posted",
            "lines": [
                {"account_number": "1000", "debit": "250.00", "credit": "0"},
                {"account_number": "4000", "debit": "0", "credit": "250.00"}
            ]}),
        )
        .expect("posted");

        // the walk from the account finds the line that moved it, with the entry named beside it
        let moved = account_postings(&graph, &scope(), "1000", 100).expect("postings");
        let postings = moved["postings"].as_array().expect("postings");
        assert_eq!(postings.len(), 1, "{moved}");
        assert_eq!(field(&postings[0], "debit"), "250.000000");
        assert_eq!(moved["total_debit"], json!("250.000000"));

        // and the other side is a different account with its own posting
        let revenue = account_postings(&graph, &scope(), "4000", 100).expect("postings");
        assert_eq!(revenue["postings"].as_array().map(Vec::len), Some(1));
        assert_eq!(revenue["total_credit"], json!("250.000000"));

        // an account nothing moved answers with no postings rather than with everything
        let untouched = account_postings(&graph, &scope(), "9999", 100).expect("postings");
        assert_eq!(untouched["postings"].as_array().map(Vec::len), Some(0));
    }

    #[test]
    fn a_journal_entry_balances_to_the_last_digit() {
        let lines = validated_lines(&json!({"lines": [
            {"account_number": "1000", "debit": "123456789012345678901.55", "credit": "0"},
            {"account_number": "4000", "debit": "0", "credit": "123456789012345678901.55"}
        ]}))
        .expect("balanced");
        assert_eq!(lines.len(), 2);
        assert_eq!(field(&lines[0], "debit"), "123456789012345678901.550000");
    }

    #[test]
    fn an_unbalanced_entry_is_refused_with_both_totals_in_the_reason() {
        let error = validated_lines(&json!({"lines": [
            {"account_number": "1000", "debit": "10.00"},
            {"account_number": "4000", "credit": "10.01"}
        ]}))
        .expect_err("unbalanced");
        let message = format!("{error}");
        assert!(message.contains("10.000000"), "{message}");
        assert!(message.contains("10.010000"), "{message}");
    }

    #[test]
    fn a_line_may_not_move_both_sides_or_nothing() {
        for lines in [
            json!([{"account_number": "1000", "debit": "1.00", "credit": "1.00"},
                   {"account_number": "4000", "credit": "1.00"}]),
            json!([{"account_number": "1000", "debit": "0", "credit": "0"},
                   {"account_number": "4000", "credit": "1.00"}]),
            json!([{"account_number": "1000", "debit": "-1.00"},
                   {"account_number": "4000", "credit": "1.00"}]),
            json!([{"account_number": "1000", "debit": "1.00"}]),
        ] {
            assert!(validated_lines(&json!({ "lines": lines })).is_err());
        }
    }

    #[test]
    fn a_balance_counts_only_posted_entries() {
        // account_balance reads the journal first, then answers from it
        let graph = FakeGraph::returning(vec![
            entry(
                "posted",
                json!([{"account_number": "1000", "debit": "10.00", "credit": "0"}]),
            ),
            entry(
                "draft",
                json!([{"account_number": "1000", "debit": "999.00", "credit": "0"}]),
            ),
        ]);
        let account = account("1000", "asset", "debit");
        let balance = account_balance(&graph, &scope(), &account, None).expect("balance");
        assert_eq!(balance, Money::parse("10.00").expect("money"));
    }

    #[test]
    fn a_trial_balance_puts_a_negative_balance_in_the_other_column() {
        let graph = FakeGraph::queue(vec![
            // the journal, then the chart
            vec![entry(
                "posted",
                json!([
                    {"account_number": "1000", "debit": "0", "credit": "25.50"},
                    {"account_number": "4000", "debit": "0", "credit": "25.50"},
                ]),
            )],
            vec![
                account("1000", "asset", "debit"),
                account("4000", "revenue", "credit"),
            ],
        ]);
        // the asset account was credited, so it carries a credit balance
        let answer = trial_balance(&graph, &scope(), &json!({})).expect("trial balance");
        assert_eq!(answer["accounts"][0]["debit"], json!("0.000000"));
        assert_eq!(answer["accounts"][0]["credit"], json!("25.500000"));
        assert_eq!(answer["accounts"][1]["credit"], json!("25.500000"));
        // an asset credited and revenue credited cannot balance: both land in the credit column
        assert_eq!(answer["is_balanced"], json!(false));
        assert_eq!(answer["total_credits"], json!("51.000000"));
    }

    #[test]
    fn the_income_statement_reads_the_period_and_shows_accounts_running_the_other_way() {
        let graph = FakeGraph::queue(vec![
            vec![
                entry(
                    "posted",
                    json!([
                        {"account_number": "4000", "debit": "0", "credit": "1000.00"},
                        {"account_number": "5000", "debit": "400.00", "credit": "0"},
                    ]),
                ),
                // a refund inside the same window pulls revenue back below zero
                entry(
                    "posted",
                    json!([
                        {"account_number": "4000", "debit": "1500.00", "credit": "0"},
                        {"account_number": "5000", "debit": "0", "credit": "1500.00"},
                    ]),
                ),
            ],
            vec![
                account("4000", "revenue", "credit"),
                account("5000", "expense", "debit"),
            ],
        ]);
        let answer = income_statement(
            &graph,
            &scope(),
            &json!({"start_date": "2026-03-01", "end_date": "2026-03-31"}),
        )
        .expect("income statement");
        // revenue nets to -500 and expenses to -1100; both are shown, so the profit is the entries' profit. Until
        // 2027-01-01 both were left out and the profit read 0.
        assert_eq!(
            answer["revenues"],
            json!([{"category": "revenue 4000", "amount": "-500.000000"}])
        );
        assert_eq!(answer["expenses"][0]["amount"], json!("-1100.000000"));
        assert_eq!(answer["net_income"], json!("600.000000"));
    }

    #[test]
    fn the_balance_sheet_lists_every_account_of_its_three_types() {
        let graph = FakeGraph::queue(vec![
            vec![entry(
                "posted",
                json!([
                    {"account_number": "1000", "debit": "500.00", "credit": "0"},
                    {"account_number": "3000", "debit": "0", "credit": "500.00"},
                ]),
            )],
            vec![
                account("1000", "asset", "debit"),
                account("2000", "liability", "credit"),
                account("3000", "equity", "credit"),
            ],
        ]);
        let answer =
            balance_sheet(&graph, &scope(), &json!({"as_of_date": "2026-03-31"})).expect("sheet");
        assert_eq!(answer["total_assets"], json!("500.000000"));
        assert_eq!(answer["total_equity"], json!("500.000000"));
        // the liability account never moved, but it is still listed at nothing
        assert_eq!(answer["liabilities"][0]["amount"], json!("0.000000"));
        assert_eq!(answer["total_liabilities_equity"], json!("500.000000"));
    }

    #[test]
    fn a_ledger_opens_with_what_happened_before_its_window() {
        let graph = FakeGraph::queue(vec![
            vec![account("1000", "asset", "debit")],
            vec![
                json!({"id": "e-1", "entry_date": "2026-02-20", "status": "posted",
                       "created_at": "2026-02-20T09:00:00",
                       "lines": [{"account_number": "1000", "debit": "100.00", "credit": "0"}]}),
                json!({"id": "e-2", "entry_date": "2026-03-05", "status": "posted",
                       "created_at": "2026-03-05T09:00:00",
                       "lines": [{"account_number": "1000", "debit": "0", "credit": "30.00"}]}),
                json!({"id": "e-3", "entry_date": "2026-03-20", "status": "posted",
                       "created_at": "2026-03-20T09:00:00",
                       "lines": [{"account_number": "1000", "debit": "5.00", "credit": "0"}]}),
            ],
        ]);
        let answer = ledger_report(
            &graph,
            &scope(),
            "1000",
            &json!({"start_date": "2026-03-01", "end_date": "2026-03-31"}),
        )
        .expect("ledger");
        assert_eq!(answer["account_type"], json!("asset"));
        assert_eq!(answer["start_balance"], json!("100.000000"));
        assert_eq!(answer["entries"].as_array().expect("rows").len(), 2);
        assert_eq!(answer["entries"][0]["balance"], json!("70.000000"));
        assert_eq!(answer["entries"][1]["balance"], json!("75.000000"));
        assert_eq!(answer["end_balance"], json!("75.000000"));
    }

    #[test]
    fn a_ledger_with_no_start_opens_on_nothing_and_counts_each_movement_once() {
        // the whole history is the window, so the opening balance is nothing. Reading the history as the opening and then
        // walking it again answered 260 for a Book that holds 130, which is the defect this pins.
        let graph = FakeGraph::queue(vec![
            vec![account("1000", "asset", "debit")],
            vec![
                json!({"id": "e-1", "entry_date": "2026-02-20", "status": "posted",
                       "created_at": "2026-02-20T09:00:00",
                       "lines": [{"account_number": "1000", "debit": "100.00", "credit": "0"}]}),
                json!({"id": "e-2", "entry_date": "2026-03-05", "status": "posted",
                       "created_at": "2026-03-05T09:00:00",
                       "lines": [{"account_number": "1000", "debit": "30.00", "credit": "0"}]}),
            ],
        ]);
        let answer = ledger_report(&graph, &scope(), "1000", &json!({})).expect("ledger");
        assert_eq!(answer["start_balance"], json!("0.000000"));
        assert_eq!(answer["entries"].as_array().expect("rows").len(), 2);
        assert_eq!(answer["end_balance"], json!("130.000000"));
    }

    #[test]
    fn the_general_ledger_runs_every_account_over_one_window() {
        // the whole book for March: 1000 opened on 100 and closed on 75, 4000 opened on nothing and closed on 75, and
        // what one account was debited is what the other was credited
        let graph = FakeGraph::queue(vec![
            vec![
                json!({"id": "e-1", "entry_date": "2026-02-20", "status": "posted",
                       "created_at": "2026-02-20T09:00:00",
                       "lines": [{"account_number": "1000", "debit": "100.00", "credit": "0"}]}),
                json!({"id": "e-2", "entry_date": "2026-03-05", "status": "posted",
                       "created_at": "2026-03-05T09:00:00", "description": "sale",
                       "lines": [{"account_number": "1000", "debit": "0", "credit": "30.00"},
                                 {"account_number": "4000", "debit": "30.00", "credit": "0"}]}),
                json!({"id": "e-3", "entry_date": "2026-03-20", "status": "posted",
                       "created_at": "2026-03-20T09:00:00", "description": "sale",
                       "lines": [{"account_number": "1000", "debit": "0", "credit": "45.00"},
                                 {"account_number": "4000", "debit": "45.00", "credit": "0"}]}),
            ],
            vec![
                account("1000", "asset", "debit"),
                account("4000", "revenue", "credit"),
            ],
        ]);
        let answer = general_ledger(
            &graph,
            &scope(),
            &json!({"start_date": "2026-03-01", "end_date": "2026-03-31"}),
        )
        .expect("general ledger");

        let accounts = answer["accounts"].as_array().expect("accounts");
        assert_eq!(accounts.len(), 2);
        assert_eq!(answer["account_count"], json!(2));
        assert_eq!(answer["movement_count"], json!(4));

        // the asset: it opened on what happened in February, moved by two credits, and closed on what is left
        assert_eq!(accounts[0]["account_number"], json!("1000"));
        assert_eq!(accounts[0]["start_balance"], json!("100.000000"));
        assert_eq!(accounts[0]["total_debit"], json!("0.000000"));
        assert_eq!(accounts[0]["total_credit"], json!("75.000000"));
        assert_eq!(accounts[0]["entries"].as_array().expect("rows").len(), 2);
        assert_eq!(accounts[0]["entries"][0]["balance"], json!("70.000000"));
        assert_eq!(accounts[0]["entries"][1]["balance"], json!("25.000000"));
        assert_eq!(accounts[0]["end_balance"], json!("25.000000"));

        // the revenue: nothing before March, so it opens on nothing and its normal side is credit
        assert_eq!(accounts[1]["account_number"], json!("4000"));
        assert_eq!(accounts[1]["start_balance"], json!("0.000000"));
        assert_eq!(accounts[1]["total_debit"], json!("75.000000"));
        assert_eq!(accounts[1]["end_balance"], json!("-75.000000"));

        // and the proof the report has to carry: over the window, debits equal credits
        assert_eq!(answer["total_debit"], json!("75.000000"));
        assert_eq!(answer["total_credit"], json!("75.000000"));
        assert_eq!(answer["is_balanced"], json!(true));
    }

    #[test]
    fn a_window_sent_as_moments_still_holds_its_first_and_last_day() {
        // the app writes a day as a moment, and an entry made on the phone carries the time it was made
        let script = || {
            vec![
                vec![
                    json!({"id": "e-1", "entry_date": "2026-03-01", "status": "posted",
                       "lines": [{"account_number": "4000", "debit": "0", "credit": "30.00"}]}),
                    json!({"id": "e-2", "entry_date": "2026-03-31T17:20:00.000", "status": "posted",
                       "lines": [{"account_number": "4000", "debit": "0", "credit": "12.00"}]}),
                ],
                vec![account("4000", "revenue", "credit")],
            ]
        };
        let window =
            json!({"start_date": "2026-03-01T00:00:00.000", "end_date": "2026-03-31T00:00:00.000"});
        let ledger =
            general_ledger(&FakeGraph::queue(script()), &scope(), &window).expect("ledger");
        assert_eq!(ledger["accounts"][0]["start_balance"], json!("0.000000"));
        assert_eq!(ledger["accounts"][0]["activity"], json!("42.000000"));
        let statement =
            income_statement(&FakeGraph::queue(script()), &scope(), &window).expect("statement");
        assert_eq!(statement["net_income"], json!("42.000000"));
    }

    #[test]
    fn the_general_ledger_says_so_when_the_window_does_not_balance() {
        // one line and no other side: the report states the imbalance rather than rounding it away
        let graph = FakeGraph::queue(vec![
            vec![entry(
                "posted",
                json!([{"account_number": "1000", "debit": "10.00", "credit": "0"}]),
            )],
            vec![account("1000", "asset", "debit")],
        ]);
        let answer = general_ledger(&graph, &scope(), &json!({})).expect("general ledger");
        assert_eq!(answer["total_debit"], json!("10.000000"));
        assert_eq!(answer["total_credit"], json!("0.000000"));
        assert_eq!(answer["is_balanced"], json!(false));
    }

    #[test]
    fn the_general_ledger_leaves_out_what_has_not_been_posted() {
        let graph = FakeGraph::queue(vec![
            vec![entry(
                "draft",
                json!([{"account_number": "1000", "debit": "10.00", "credit": "0"}]),
            )],
            vec![account("1000", "asset", "debit")],
        ]);
        let answer = general_ledger(&graph, &scope(), &json!({})).expect("general ledger");
        assert_eq!(answer["movement_count"], json!(0));
        // the account is still listed, at nothing: a chart account that has not moved is not a missing account
        assert_eq!(answer["account_count"], json!(1));
        assert_eq!(answer["accounts"][0]["entries"], json!([]));
        assert_eq!(answer["accounts"][0]["end_balance"], json!("0.000000"));
    }

    #[test]
    fn the_general_ledger_narrows_to_the_account_it_was_asked_for() {
        let graph = FakeGraph::queue(vec![
            vec![entry(
                "posted",
                json!([{"account_number": "4000", "debit": "0", "credit": "20.00"}]),
            )],
            vec![
                account("1000", "asset", "debit"),
                account("4000", "revenue", "credit"),
            ],
        ]);
        let answer =
            general_ledger(&graph, &scope(), &json!({"account_number": "4000"})).expect("ledger");
        assert_eq!(answer["account_count"], json!(1));
        assert_eq!(answer["accounts"][0]["account_number"], json!("4000"));
    }

    #[test]
    fn the_general_ledger_refuses_an_account_the_chart_does_not_hold() {
        // an empty report would read as "this account did nothing", which is a different statement
        let graph = FakeGraph::queue(vec![vec![], vec![account("1000", "asset", "debit")]]);
        assert!(general_ledger(&graph, &scope(), &json!({"account_number": "9999"})).is_err());
    }

    #[test]
    fn one_account_reads_the_same_in_the_general_ledger_as_in_its_own() {
        // the two reports share one body, and this is what says so: the same Book, the same window, the same answer
        let chart = vec![account("1000", "asset", "debit")];
        let journal = vec![
            json!({"id": "e-1", "entry_date": "2026-02-20", "status": "posted",
                   "created_at": "2026-02-20T09:00:00",
                   "lines": [{"account_number": "1000", "debit": "100.00", "credit": "0"}]}),
            json!({"id": "e-2", "entry_date": "2026-03-05", "status": "posted",
                   "created_at": "2026-03-05T09:00:00", "description": "sale",
                   "source_module": "Sales",
                   "lines": [{"account_number": "1000", "debit": "0", "credit": "30.00"}]}),
        ];
        // the two doors read in their own order: one account looks up the account first, the book reads the journal first
        let alone_script = || vec![chart.clone(), journal.clone()];
        let book_script = || vec![journal.clone(), chart.clone()];
        let window = json!({"start_date": "2026-03-01", "end_date": "2026-03-31"});
        let alone = ledger_report(&FakeGraph::queue(alone_script()), &scope(), "1000", &window)
            .expect("one account");
        let mut asked = window.clone();
        asked["account_number"] = json!("1000");
        let among =
            general_ledger(&FakeGraph::queue(book_script()), &scope(), &asked).expect("the book");
        assert_eq!(alone, among["accounts"][0]);
    }

    #[test]
    fn an_account_holding_journal_lines_cannot_be_deleted() {
        let graph = FakeGraph::queue(vec![
            vec![account("1000", "asset", "debit")],
            vec![entry(
                "posted",
                json!([{"account_number": "1000", "debit": "1.00", "credit": "0"}]),
            )],
        ]);
        assert!(delete_account(&graph, &scope(), "1000").is_err());
        // nothing was deleted: the two reads were the whole conversation
        assert_eq!(graph.statements(), 2);
    }

    #[test]
    fn a_created_account_answers_with_the_fields_it_was_written_from() {
        let graph = FakeGraph::queue(vec![vec![], vec![json!({"id": "a-1"})]]);
        let answer = create_account(
            &graph,
            &scope(),
            &json!({"account_number": "1000", "name": "Cash", "account_type": "asset",
                    "normal_balance": "debit"}),
        )
        .expect("created");
        assert_eq!(answer["account_number"], json!("1000"));
        assert_eq!(answer["account_type"], json!("asset"));
        assert_eq!(answer["id"], json!("a-1"));
    }

    #[test]
    fn an_account_number_cannot_be_taken_twice() {
        let graph = FakeGraph::returning(vec![account("1000", "asset", "debit")]);
        assert!(create_account(
            &graph,
            &scope(),
            &json!({"account_number": "1000", "name": "Cash"})
        )
        .is_err());
    }

    #[test]
    fn a_posted_entry_cannot_be_edited_or_deleted() {
        let graph = FakeGraph::returning(vec![entry(
            "posted",
            json!([{"account_number": "1000", "debit": "1.00", "credit": "0"}]),
        )]);
        let edited = update_entry(&graph, &scope(), "e-1", &json!({"description": "changed"}));
        assert!(edited.is_err(), "a posted entry is immutable");
        assert!(delete_entry(&graph, &scope(), "e-1").is_err());
    }

    #[test]
    fn a_draft_entry_can_be_deleted() {
        let graph = FakeGraph::queue(vec![
            vec![entry(
                "draft",
                json!([{"account_number": "1000", "debit": "1.00", "credit": "0"}]),
            )],
            vec![json!({"id": "e-1"})],
        ]);
        let answer = delete_entry(&graph, &scope(), "e-1").expect("deleted");
        assert_eq!(answer["ok"], json!(true));
    }

    #[test]
    fn an_entry_is_stamped_over_the_stamp_before_it() {
        let graph = FakeGraph::queue(vec![
            // the chart, once per line, then the months closed, then the chain, then the write
            vec![
                account("1000", "asset", "debit"),
                account("4000", "revenue", "credit"),
            ],
            vec![
                account("1000", "asset", "debit"),
                account("4000", "revenue", "credit"),
            ],
            vec![],
            vec![
                json!({"id": "e-9", "created_at": "2026-01-01T00:00:00", "entry_hash": "ab".repeat(32)}),
            ],
            vec![json!({"id": "e-1"})],
        ]);
        let answer = create_entry(
            &graph,
            &scope(),
            &json!({"entry_date": "2026-03-15", "status": "posted",
            "lines": [
                {"account_number": "1000", "debit": "10.00"},
                {"account_number": "4000", "credit": "10.00"}
            ]}),
        )
        .expect("entry");
        assert_eq!(answer["prev_hash"], json!("ab".repeat(32)));
        assert_eq!(answer["hash_format"], json!("1"));
        let stamp = answer["entry_hash"].as_str().expect("stamp");
        assert_eq!(stamp.len(), 64);
    }

    #[test]
    fn a_chain_of_one_entry_verifies_against_the_genesis_stamp() {
        let mut body = json!({"id": "e-1", "entry_date": "2026-03-15", "description": "sale",
                              "reference_number": "", "source_module": "Manual", "status": "posted",
                              "created_at": "2026-03-15T10:00:00",
                              "lines": [{"account_number": "1000", "debit": "10.000000",
                                         "credit": "0.000000", "description": ""}]});
        let payload = entry_payload("e-1", &body);
        let stamp = compute_entry_hash(GENESIS_HASH, &payload).expect("stamp");
        body["entry_hash"] = json!(stamp);
        body["prev_hash"] = json!(GENESIS_HASH);

        let graph = FakeGraph::returning(vec![body]);
        let answer = verify_chain(&graph, &scope()).expect("integrity");
        assert_eq!(answer["valid"], json!(true));
        assert_eq!(answer["entries_checked"], json!(1));
        assert_eq!(answer["legacy_stamped"], json!([]));
    }

    #[test]
    fn a_history_that_moves_from_the_old_stamp_to_format_one_verifies_and_a_change_after_the_move_is_found(
    ) {
        let line = |debit: &str, credit: &str, account: &str| json!({"account_number": account, "debit": debit, "credit": credit, "description": "", "line_no": 1});
        let mut old = json!({"id": "e-1", "entry_date": "2026-03-15", "description": "sale",
                             "reference_number": "", "source_module": "Manual", "status": "posted",
                             "created_at": "2026-03-15T10:00:00",
                             "lines": [line("10.000000", "0.000000", "1000")]});
        let first = compute_entry_hash(GENESIS_HASH, &entry_payload("e-1", &old)).expect("stamp");
        old["entry_hash"] = json!(first);
        old["prev_hash"] = json!(GENESIS_HASH);
        let mut new = json!({"id": "e-2", "entry_date": "2026-03-16", "description": "rent",
                             "reference_number": "", "source_module": "Manual", "status": "posted",
                             "created_at": "2026-03-16T10:00:00", "hash_format": "1", "ledger_book": "book-1",
                             "lines": [line("5.000000", "0.000000", "6000")]});
        let second = stamp_stored(&first, &new).expect("stamp");
        new["entry_hash"] = json!(second);
        new["prev_hash"] = json!(first);
        assert!(journal_stamp_matches(&new));
        let whole = verify_journal_snapshot(vec![old.clone(), new.clone()]);
        assert_eq!(
            (whole["valid"].clone(), whole["entries_checked"].clone()),
            (json!(true), json!(2)),
            "{whole}"
        );
        let mut moved = new.clone();
        moved["ledger_book"] = json!("book-2");
        assert!(!journal_stamp_matches(&moved));
        let mut edited = new;
        edited["lines"][0]["account_number"] = json!("6100");
        assert!(!journal_stamp_matches(&edited));
        let broken = verify_journal_snapshot(vec![old, edited]);
        assert_eq!(broken["valid"], json!(false), "{broken}");
    }

    #[test]
    fn an_entry_stamped_the_old_way_still_verifies() {
        let mut body = json!({"id": "e-1", "entry_date": "2026-03-15", "description": "sale",
                              "reference_number": "", "source_module": "Manual", "status": "posted",
                              "created_at": "2026-03-15T10:00:00",
                              "lines": [{"account_number": "1000", "debit": "10.000000",
                                         "credit": "0.000000", "description": ""}]});
        // the pre-port rendering: amounts as floating-point numbers
        let stamp = compute_entry_hash(GENESIS_HASH, &legacy_payload("e-1", &body)).expect("stamp");
        body["entry_hash"] = json!(stamp);
        body["prev_hash"] = json!(GENESIS_HASH);

        let graph = FakeGraph::returning(vec![body]);
        let answer = verify_chain(&graph, &scope()).expect("integrity");
        assert_eq!(answer["valid"], json!(true));
        assert_eq!(answer["legacy_stamped"], json!(["e-1"]));
    }

    #[test]
    fn a_retroactive_change_breaks_the_chain() {
        let mut first = json!({"id": "e-1", "entry_date": "2026-03-15", "description": "sale",
                               "reference_number": "", "source_module": "Manual", "status": "posted",
                               "created_at": "2026-03-15T10:00:00",
                               "lines": [{"account_number": "1000", "debit": "10.000000",
                                          "credit": "0.000000", "description": ""}]});
        let stamp = compute_entry_hash(GENESIS_HASH, &entry_payload("e-1", &first)).expect("stamp");
        first["entry_hash"] = json!(stamp);
        first["prev_hash"] = json!(GENESIS_HASH);
        // the amount is changed under the stored stamp
        first["lines"][0]["debit"] = json!("99.000000");

        let graph = FakeGraph::returning(vec![first]);
        let answer = verify_chain(&graph, &scope()).expect("integrity");
        assert_eq!(answer["valid"], json!(false));
        assert!(!answer["errors"].as_array().expect("errors").is_empty());
    }

    #[test]
    fn a_reference_number_is_unique_only_for_the_modules_the_service_checks() {
        let graph = FakeGraph::queue(vec![
            vec![
                account("1000", "asset", "debit"),
                account("4000", "revenue", "credit"),
            ],
            vec![
                account("1000", "asset", "debit"),
                account("4000", "revenue", "credit"),
            ],
            vec![
                json!({"id": "e-9", "reference_number": "INV-1", "source_module": "Invoicing",
                        "created_at": "2026-01-01T00:00:00", "entry_hash": "abc"}),
            ],
        ]);
        let clash = create_entry(
            &graph,
            &scope(),
            &json!({"entry_date": "2026-03-15", "reference_number": "INV-1",
                    "source_module": "Invoicing", "status": "posted",
                    "lines": [{"account_number": "1000", "debit": "10.00"},
                              {"account_number": "4000", "credit": "10.00"}]}),
        );
        assert!(clash.is_err(), "the reference is taken for Invoicing");

        // a module outside the checked set may reuse it
        let graph = FakeGraph::queue(vec![
            vec![
                account("1000", "asset", "debit"),
                account("4000", "revenue", "credit"),
            ],
            vec![
                account("1000", "asset", "debit"),
                account("4000", "revenue", "credit"),
            ],
            vec![
                json!({"id": "e-9", "reference_number": "INV-1", "source_module": "Invoicing",
                        "created_at": "2026-01-01T00:00:00", "entry_hash": "abc"}),
            ],
            vec![json!({"id": "e-1"})],
        ]);
        create_entry(
            &graph,
            &scope(),
            &json!({"entry_date": "2026-03-15", "reference_number": "INV-1",
                    "source_module": "Payroll",
                    "lines": [{"account_number": "1000", "debit": "10.00"},
                              {"account_number": "4000", "credit": "10.00"}]}),
        )
        .expect("a module outside the checked set");
    }

    #[test]
    fn an_entry_naming_an_account_the_book_does_not_own_is_refused() {
        let graph = FakeGraph::returning(vec![account("1000", "asset", "debit")]);
        let refused = create_entry(
            &graph,
            &scope(),
            &json!({"entry_date": "2026-03-15",
                    "lines": [{"account_number": "1000", "debit": "10.00"},
                              {"account_number": "9999", "credit": "10.00"}]}),
        );
        assert!(refused.is_err());
    }

    #[test]
    fn the_reports_and_the_guard_on_an_account_see_every_entry() {
        let graph = vimbai_store::sqlite::SqliteGraph::in_memory().expect("a store");
        for (number, kind) in [("1000", "asset"), ("4000", "revenue"), ("5000", "expense")] {
            let account = json!({"account_number": number, "name": number, "account_type": kind});
            Records::new(&graph, LEDGER_ACCOUNT)
                .create(&scope(), &account)
                .expect("an account");
        }
        // the first entry is the only one on account 5000; it has to be found behind 4,004 newer ones
        for count in 0..4005 {
            let other = if count == 0 { "5000" } else { "4000" };
            let entry = json!({"entry_date": "2026-01-05", "status": "posted"});
            let lines = [
                json!({"account_number": "1000", "debit": "1.00", "credit": "0"}),
                json!({"account_number": other, "debit": "0", "credit": "1.00"}),
            ];
            Records::new(&graph, JOURNAL_ENTRY)
                .create_with_children(&scope(), &entry, JOURNAL_LINE, &lines, "entry_id")
                .expect("an entry");
        }
        let balance = trial_balance(&graph, &scope(), &json!({})).expect("a trial balance");
        assert_eq!(balance["total_debits"], json!("4005.000000"), "{balance}");
        assert!(delete_account(&graph, &scope(), "5000").is_err());
    }
}
