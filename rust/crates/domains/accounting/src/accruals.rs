//! The period-end journals: a cost that belongs to a month nobody has billed yet, and money paid now for something that
//! will be used later.
//!
//! Both exist because a month's profit has to be true even when the paperwork is not. Two ordinary cases:
//!
//! * *An accrual.* The electricity for November is used in November and the bill arrives in December. If November's profit
//!   waited for the bill, it would look better than the month really was and December would carry a cost it did not cause.
//!   So November takes the cost on an estimate and owes it: the cost is charged and a liability stands in its place. When
//!   the bill does arrive it is posted as any bill is, and the estimate is reversed, so the month ends up carrying the real
//!   figure and not both;
//! * *A prepayment.* A year of insurance is paid in one go in January. The money has left, but eleven twelfths of it buys
//!   something the business has not used yet, so it is not January's cost: it is an asset that is spent down month by
//!   month. Each month takes its share out of the asset and into the cost, and what is left is what is still to be used.
//!
//! What this keeps, and why:
//!
//! * an accrual is an estimate, so it carries no tax. Tax belongs to the document that charges it, and an estimate is not
//!   one: when the bill arrives its tax is reclaimed there, once;
//! * a correction is a reversing entry, never an edit. The books are a record of what was believed at the time, so the
//!   estimate stays visible with its reversal beside it and the bill stands on its own;
//! * a prepayment's months are split exactly, with the odd cent going to the earliest months so the parts add back to what
//!   was paid. A year of 1,000.00 is not twelve times 83.33;
//! * a month that has been closed is not written into, and a month cannot be released twice: releasing it again would spend
//!   the same money a second time;
//! * money that left the account is recorded in the cash book in the same act as its double entry, so the cash book cannot
//!   believe the bank still holds money the ledger has already spent. Vimbai does not move the money: it records what
//!   already left.
//!
//! The accounts are found by what the Book's own chart calls them and by their type, never by a number, and a caller may
//! name them when a Book numbers its chart its own way.

pub mod accrued_expenses;
pub mod accrued_income;
pub mod deferred_income;
pub mod lifecycle;
pub mod measurement;
pub mod prepayments;
pub mod recognition;
pub mod schedules;

use serde_json::{json, Value};
use vimbai_books::configuration::figures::RECORDED_IN;
use vimbai_common::Money;
use vimbai_store::amounts::{wire, WIRE_AMOUNT_SCALE};
use vimbai_store::read::{field, journal_amount, or_default, refused, text};
use vimbai_store::write::remember;
use vimbai_store::{
    BookScope, ExpensePosting, Graph, PostingReceipt, Records, StoreError, ACCRUAL, CASH_ENTRY,
    JOURNAL_ENTRY, JOURNAL_LINE, PREPAYMENT,
};

use crate::cashbook;
use crate::foreign_currency::functional_currency::{former_money_of_entry, posted_with_journals};
use crate::ledger_book;
use crate::periods;
/// The cost account an accrual or a prepayment belongs to, which only the business can say.
///
/// There is no such thing as "the expense account": a Book keeps several, and guessing one would charge a cost to an
/// account nobody chose. An unnamed cost is refused with the accounts the Book does keep, so the answer is a choice.
fn cost_account<G: Graph + ?Sized>(
    graph: &G,
    scope: &BookScope,
    payload: &Value,
) -> Result<String, StoreError> {
    let named = text(payload, "expense_account");
    if named.trim().is_empty() {
        return Err(refused(&format!(
            "Say which cost this belongs to: the expense account it should carry. This Book keeps {}.",
            accounts_of(graph, scope, "expense")?
        )));
    }
    account_for_purpose(graph, scope, &named, "", "expense")
}

use crate::subsidiary_journals::{
    account_for_purpose, account_named, accounts_of, must_be_open, positive, post_payload,
};

/// The month a document belongs to, as a period, and the day it is dated in the books.
fn month_of(payload: &Value, key: &str) -> Result<(String, String), StoreError> {
    let stated = text(payload, key);
    let Some(period) = periods::period_of(&stated) else {
        return Err(refused(&format!(
            "Say which month this belongs to, as a period such as 2026-11, in {key}."
        )));
    };
    let Some(last) = periods::last_day_of(&period) else {
        return Err(refused("That period does not read as a month."));
    };
    Ok((period, last))
}

// ---------------------------------------------------------------------------------------------------------------
// Accruals: a cost that belongs to a month nobody has billed yet.
// ---------------------------------------------------------------------------------------------------------------

fn accrual_request_id(scope: &BookScope, payload: &Value) -> Result<String, StoreError> {
    let mut request = payload.clone();
    if let Some(fields) = request.as_object_mut() {
        fields.remove("created_at");
        fields.remove("updated_at");
    }
    vimbai_ledger_core::hash_chain::genesis_stamp(
        &json!({"version": "accrual-request-v1", "book": scope.book_id, "request": request}),
    )
    .map_err(|_| refused("Could not identify this accrual request."))
}

/// Recover the original result of a committed estimate without making a new posting.
pub fn committed_accrual(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    request: &Value,
) -> Result<Option<Value>, StoreError> {
    if !graph.supports_atomic_posting_receipts() {
        return Ok(None);
    }
    accrual_creation_receipt(graph, scope, &accrual_request_id(scope, request)?)
}

fn accrual_creation_receipt(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    id: &str,
) -> Result<Option<Value>, StoreError> {
    let mut receipt = match Records::new(graph, ACCRUAL).get(scope, id) {
        Ok(receipt) => receipt,
        Err(StoreError::NotFound) => return Ok(None),
        Err(error) => return Err(error),
    };
    let unverified = || {
        StoreError::Conflict(
            "This estimate's original posting could not be verified. Review its journal.".into(),
        )
    };
    let original = Records::new(graph, JOURNAL_ENTRY)
        .get_with_children(scope, field(&receipt, "journal_entry_id"), JOURNAL_LINE)
        .map_err(|error| match error {
            StoreError::NotFound => unverified(),
            other => other,
        })?;
    let lines = original["lines"].as_array().ok_or_else(unverified)?;
    if !ledger_book::journal_stamp_matches(&original) {
        return Err(unverified());
    }
    vimbai_store::verify_accrual_journal(&receipt, &original, lines).map_err(|_| unverified())?;

    // This is the creation response. Reversal status is available from the accrual list.
    receipt["reversal_entry_id"] = json!("");
    receipt["reversed_on"] = json!("");
    Ok(Some(receipt))
}

fn exact_input_amount(payload: &Value, key: &str) -> Result<Money, StoreError> {
    if payload
        .get(key)
        .and_then(Value::as_number)
        .is_some_and(|number| number.is_f64())
    {
        return Err(refused(&format!(
            "Give {key} as a decimal string to preserve its exact value."
        )));
    }
    journal_amount(payload, key)
}

/// `POST /accruals`: charge a month with a cost it has used but not been billed for, and owe it.
pub fn record_accrual(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    payload: &Value,
) -> Result<Value, StoreError> {
    let retry = if graph.supports_atomic_posting_receipts() {
        let id = accrual_request_id(scope, payload)?;
        if let Some(receipt) = accrual_creation_receipt(graph, scope, &id)? {
            return Ok(receipt);
        }
        Some(id)
    } else {
        None
    };

    let original = exact_input_amount(payload, "amount")?;
    if original.is_zero() || original.is_negative() {
        return Err(refused(
            "An accrual has to be more than nothing: say what it is.",
        ));
    }
    let currency = vimbai_common::document_money::named_currency(payload.get("currency"));
    let rate = if payload["exchange_rate"]
        .as_str()
        .is_some_and(|stated| stated.trim().is_empty())
    {
        Money::zero()
    } else {
        exact_input_amount(payload, "exchange_rate")?
    };
    let foreign =
        !currency.is_empty() && currency != crate::document_currency::book_currency(graph, scope)?;
    let one = Money::from_i64(1);
    let amount = if foreign {
        if rate.is_zero() || rate.is_negative() {
            return Err(refused(
                "A foreign-currency accrual requires a positive exchange rate.",
            ));
        }
        original.times(&rate)
    } else {
        if !rate.is_zero() && rate != one {
            return Err(refused(
                "An accrual in the Book's currency must use exchange rate 1 or leave it out.",
            ));
        }
        original.clone()
    };
    if [&original, &rate, &amount]
        .into_iter()
        .any(|figure| figure.round(WIRE_AMOUNT_SCALE) != *figure)
    {
        return Err(refused("The accrual or its converted amount uses more decimal places than the journal supports."));
    }
    let (period, entry_date) = month_of(payload, "period")?;
    let expense = cost_account(graph, scope, payload)?;
    let accrued = account_named(
        graph,
        scope,
        payload,
        "accrued_account",
        "accrued",
        "liability",
    )?;
    if expense == accrued {
        return Err(refused(
            "The cost and the liability it stands in place of cannot be the same account.",
        ));
    }
    let what = text(payload, "description");
    let note = if what.trim().is_empty() {
        format!("Accrued cost for {period}")
    } else {
        format!("Accrued cost for {period}: {what}")
    };
    // one estimate per cost per month, named so: the ledger refuses a reference it has already posted, which is what stops
    // the same month being charged twice by a second press of the button
    let reference = format!("ACR-{period}-{expense}");
    // dated in the month whose profit it changes, not on the day somebody pressed the button
    let dated = json!({"entry_date": entry_date, "created_at": text(payload, "created_at")});
    let posting = post_payload(
        &dated,
        format!("Accruals Journal: {reference}"),
        &reference,
        "AccrualsJournal",
        &expense,
        &accrued,
        &amount,
        &note,
    );
    let mut receipt = json!({
        "period": period,
        "entry_date": entry_date,
        "expense_account": expense,
        "accrued_account": accrued,
        "amount": wire(&amount),
        "description": what,
        "document_currency": if foreign { currency } else { String::new() },
        "document_rate": if foreign { wire(&rate) } else { json!("") },
        "document_amount": if foreign { wire(&original) } else { json!("") },
        "reversal_entry_id": "",
        "reversed_on": "",
        "notes": text(payload, "notes"),
        "created_at": text(payload, "created_at"),
    });
    if let Some(id) = retry {
        receipt["id"] = json!(id);
        return match ledger_book::create_posting_with_receipt(
            graph,
            scope,
            &posting,
            PostingReceipt::Accrual(receipt),
        ) {
            Ok(saved) => Ok(saved),
            Err(error) => accrual_creation_receipt(graph, scope, &id)?.ok_or(error),
        };
    }
    let entry = ledger_book::create_entry(graph, scope, &posting)?;
    receipt["journal_entry_id"] = entry["id"].clone();
    remember(graph, scope, ACCRUAL, receipt)
}

fn reversal_date(accrual: &Value, payload: &Value) -> Result<String, StoreError> {
    let stated = text(payload, "reversed_on");
    let date = if stated.trim().is_empty() {
        let month = periods::period_of(field(accrual, "period"))
            .ok_or_else(|| refused("The accrual period is invalid. Review the estimate."))?;
        periods::first_day_after(&month)
    } else {
        stated.trim().to_owned()
    };
    if vimbai_common::dates::day_of(&date)
        .map(vimbai_common::dates::date_of)
        .as_deref()
        != Some(date.as_str())
    {
        return Err(refused(
            "Give the reversal date as a valid calendar day, such as 2026-12-01.",
        ));
    }
    Ok(date)
}

fn unverified_reversal() -> StoreError {
    StoreError::Conflict(
        "This estimate's reversal could not be verified. Review its journal.".into(),
    )
}

fn load_reversal_entry(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    id: &str,
) -> Result<Value, StoreError> {
    match Records::new(graph, JOURNAL_ENTRY).get_with_children(scope, id, JOURNAL_LINE) {
        Err(StoreError::NotFound) => Err(unverified_reversal()),
        result => result,
    }
}

fn verified_accrual_origin<'a>(
    accrual: &Value,
    original: &'a Value,
) -> Result<&'a [Value], StoreError> {
    if !ledger_book::journal_stamp_matches(original) {
        return Err(unverified_reversal());
    }
    let Some(lines) = original["lines"].as_array() else {
        return Err(unverified_reversal());
    };
    vimbai_store::verify_accrual_journal(accrual, original, lines)
        .map_err(|_| unverified_reversal())?;
    Ok(lines)
}

fn verified_accrual_receipt(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    accrual: &Value,
) -> Result<Option<Value>, StoreError> {
    let original_id = field(accrual, "journal_entry_id");
    let stamped_id = field(accrual, "reversal_entry_id");
    if original_id.is_empty() {
        return Err(unverified_reversal());
    }
    let linked = graph.store_shared_where(
        JOURNAL_ENTRY,
        &scope.book_id,
        "reverses_entry_id",
        json!(original_id),
    )?;
    let [candidate] = linked.as_slice() else {
        return if linked.is_empty()
            && stamped_id.is_empty()
            && field(accrual, "reversed_on").is_empty()
        {
            Ok(None)
        } else {
            Err(unverified_reversal())
        };
    };
    // The posting may have committed since the caller first read the accrual.
    let refreshed;
    let accrual = if stamped_id.is_empty() {
        refreshed = Records::new(graph, ACCRUAL).get(scope, field(accrual, "id"))?;
        if field(&refreshed, "journal_entry_id") != original_id {
            return Err(unverified_reversal());
        }
        &refreshed
    } else {
        accrual
    };
    let stamped_id = field(accrual, "reversal_entry_id");
    let reversal_id = field(candidate, "id");
    if reversal_id.is_empty() || (!stamped_id.is_empty() && stamped_id != reversal_id) {
        return Err(unverified_reversal());
    }
    let reversal = load_reversal_entry(graph, scope, reversal_id)?;
    let original = load_reversal_entry(graph, scope, original_id)?;
    let date = field(&reversal, "entry_date");
    if date.is_empty()
        || field(&reversal, "status") != "posted"
        || field(&reversal, "reverses_entry_id") != original_id
        || (!field(accrual, "reversed_on").is_empty() && field(accrual, "reversed_on") != date)
        || !ledger_book::journal_stamp_matches(&reversal)
    {
        return Err(unverified_reversal());
    }
    let lines = verified_accrual_origin(accrual, &original)?;
    let Some(mirror) = reversal["lines"].as_array() else {
        return Err(unverified_reversal());
    };
    vimbai_store::verify_journal_reversal(&scope.book_id, lines, mirror)
        .map_err(|_| unverified_reversal())?;

    let mut receipt = accrual.clone();
    receipt["reversal_entry_id"] = json!(reversal_id);
    receipt["reversed_on"] = json!(date);
    if stamped_id.is_empty() {
        receipt["reversal_evidence"] = json!("verified_legacy");
    }
    Ok(Some(receipt))
}

fn reversal_replay(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    accrual: &Value,
    date: &str,
) -> Result<Option<Value>, StoreError> {
    let committed = verified_accrual_receipt(graph, scope, accrual)?;
    if let Some(receipt) = &committed {
        let original_date = field(receipt, "reversed_on");
        if original_date != date {
            return Err(StoreError::Conflict(format!("This estimate was already reversed on {original_date}. Review the journal before making another correction.")));
        }
    }
    Ok(committed)
}

/// Recover the result of a committed accrual reversal without making a new posting.
pub fn committed_accrual_reversal(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    request: &Value,
) -> Result<Option<Value>, StoreError> {
    let id = text(request, "accrual_id");
    if !graph.supports_atomic_posting_receipts() || id.trim().is_empty() {
        return Ok(None);
    }
    let accrual = match Records::new(graph, ACCRUAL).get(scope, id.trim()) {
        Ok(accrual) => accrual,
        Err(StoreError::NotFound) => return Ok(None),
        Err(error) => return Err(error),
    };
    reversal_replay(graph, scope, &accrual, &reversal_date(&accrual, request)?)
}

/// `POST /accruals/reverse`: take an estimate back out, by reversing entry.
///
/// The estimate is not edited and it is not deleted: the month it belongs to stays as it was believed, and the reversal is
/// what undoes it. A retry with the committed date recovers the same reversal on transactional stores.
pub fn reverse_accrual(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    payload: &Value,
) -> Result<Value, StoreError> {
    let accrual_id = text(payload, "accrual_id");
    if accrual_id.trim().is_empty() {
        return Err(refused("Say which accrual to reverse."));
    }
    let held = Records::new(graph, ACCRUAL);
    let accrual = held.get(scope, accrual_id.trim())?;
    let on = reversal_date(&accrual, payload)?;
    if graph.supports_atomic_posting_receipts() {
        if let Some(receipt) = reversal_replay(graph, scope, &accrual, &on)? {
            return Ok(receipt);
        }
        must_be_open(graph, scope, &on)?;
        let original = load_reversal_entry(graph, scope, field(&accrual, "journal_entry_id"))?;
        verified_accrual_origin(&accrual, &original)?;
        return match ledger_book::write_reversal(
            graph,
            scope,
            &original,
            Some(&on),
            Some(PostingReceipt::AccrualReversal(accrual.clone())),
        ) {
            Ok(receipt) => Ok(receipt),
            Err(error) => {
                let current = held.get(scope, accrual_id.trim())?;
                if field(&current, "journal_entry_id") != field(&accrual, "journal_entry_id") {
                    return Err(unverified_reversal());
                }
                reversal_replay(graph, scope, &current, &on)?.ok_or(error)
            }
        };
    }
    if !field(&accrual, "reversal_entry_id").trim().is_empty() {
        return Err(refused(&format!(
            "The accrual for {} has already been reversed. One estimate has one reversal.",
            field(&accrual, "period")
        )));
    }
    must_be_open(graph, scope, &on)?;
    let reversal =
        ledger_book::reverse_entry(graph, scope, field(&accrual, "journal_entry_id"), Some(&on))?;
    let reversal_id = field(&reversal, "id").to_string();
    let updated = held.update(
        scope,
        accrual_id.trim(),
        &json!({"reversal_entry_id": reversal_id, "reversed_on": on}),
    )?;
    Ok(updated)
}

/// `GET /accruals`: what the Book has accrued, newest month first, with the ones still standing marked.
pub fn list_accruals<G: Graph + ?Sized>(
    graph: &G,
    scope: &BookScope,
    query: &Value,
) -> Result<Value, StoreError> {
    let period = text(query, "period");
    let mut rows: Vec<Value> = Records::new(graph, ACCRUAL)
        .all_or_page(scope, 5000)?
        .into_iter()
        .filter(|row| period.trim().is_empty() || field(row, "period") == period.trim())
        .collect();
    rows.sort_by(|a, b| {
        field(b, "period")
            .cmp(field(a, "period"))
            .then_with(|| field(a, "expense_account").cmp(field(b, "expense_account")))
    });
    if graph.supports_atomic_posting_receipts() {
        for row in &mut rows {
            match verified_accrual_receipt(graph, scope, row) {
                Ok(Some(verified)) => *row = verified,
                Ok(None) => {}
                Err(StoreError::Conflict(_)) => row["reversal_evidence"] = json!("needs_review"),
                Err(error) => return Err(error),
            }
        }
    }
    posted_with_journals(graph, scope, rows, &["amount"]).map(Value::Array)
}

// ---------------------------------------------------------------------------------------------------------------
// Prepayments: money paid now for something the business has not used yet.
// ---------------------------------------------------------------------------------------------------------------

/// The months a cover runs for, from the month it starts, as `2026-01` and on.
fn cover_months(from: &str, months: i64) -> Result<Vec<String>, StoreError> {
    let Some(start) = periods::period_of(from) else {
        return Err(refused(
            "Say which month the cover starts, as a period such as 2026-01, in covers_from.",
        ));
    };
    let year: i32 = start[0..4]
        .parse()
        .map_err(|_| refused("That period does not read as a month."))?;
    let month: i32 = start[5..7]
        .parse()
        .map_err(|_| refused("That period does not read as a month."))?;
    if months > i64::from((10_000 - year) * 12 - (month - 1)) {
        return Err(refused(
            "The prepayment extends beyond the supported calendar.",
        ));
    }
    let mut covered = Vec::new();
    for step in 0..months {
        let walked = month + step as i32 - 1;
        let year = year + walked / 12;
        let month = walked % 12 + 1;
        covered.push(format!("{year:04}-{month:02}"));
    }
    Ok(covered)
}

/// What each month of a cover costs, split exactly: the odd cent goes to the earliest months so the parts add back to what
/// was paid rather than leaving a fraction nobody can spend.
fn share_out(total: &Money, months: usize) -> Vec<Money> {
    let weights = vec![Money::from_i64(1); months];
    total.allocate(&weights, 2)
}

fn prepayment_request_id(scope: &BookScope, payload: &Value) -> Result<String, StoreError> {
    let mut request = payload.clone();
    if let Some(fields) = request.as_object_mut() {
        fields.remove("created_at");
        fields.remove("updated_at");
    }
    vimbai_ledger_core::hash_chain::genesis_stamp(
        &json!({"version": "prepayment-request-v1", "book": scope.book_id, "request": request}),
    )
    .map_err(|_| refused("Could not identify this prepayment request."))
}

#[derive(PartialEq, Eq)]
enum PrepaymentCreationEvidence {
    Verified,
    VerifiedLegacy,
    NeedsReview(&'static str),
}

impl PrepaymentCreationEvidence {
    fn to_value(&self) -> Value {
        match self {
            Self::Verified => json!({"verification": "verified"}),
            Self::VerifiedLegacy => json!({"verification": "verified_legacy"}),
            Self::NeedsReview(reason) => json!({"verification": "needs_review", "reason": reason}),
        }
    }
}

fn inspect_prepayment_creation(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    receipt: &Value,
) -> Result<PrepaymentCreationEvidence, StoreError> {
    use PrepaymentCreationEvidence::{NeedsReview, Verified, VerifiedLegacy};

    let journal_id = field(receipt, "journal_entry_id");
    if journal_id.is_empty() {
        return Ok(NeedsReview("missing_journal"));
    }
    let journal =
        match Records::new(graph, JOURNAL_ENTRY).get_with_children(scope, journal_id, JOURNAL_LINE)
        {
            Ok(journal) => journal,
            Err(StoreError::NotFound) => return Ok(NeedsReview("missing_journal")),
            Err(error) => return Err(error),
        };
    let Some(lines) = journal["lines"].as_array() else {
        return Ok(NeedsReview("unverified_journal"));
    };
    if !ledger_book::journal_stamp_matches(&journal) {
        return Ok(NeedsReview("unverified_journal"));
    }

    let cash_id = field(receipt, "cash_entry_id");
    if cash_id.is_empty() {
        return Ok(NeedsReview("missing_cash_entry"));
    }
    let cash = match Records::new(graph, CASH_ENTRY).get(scope, cash_id) {
        Ok(cash) => cash,
        Err(StoreError::NotFound) => return Ok(NeedsReview("missing_cash_entry")),
        Err(error) => return Err(error),
    };
    if vimbai_store::verify_prepayment_creation(receipt, &cash, &journal, lines).is_err() {
        return Ok(NeedsReview("inconsistent_posting"));
    }
    match field(&cash, "journal_entry_id") {
        linked if linked == journal_id => Ok(Verified),
        "" => {
            // Historical cash entries did not carry a journal ID. Require a single candidate
            // for the recorded account, voucher and day before reporting the old evidence.
            let candidates = graph.store_shared_where(
                CASH_ENTRY,
                &scope.book_id,
                "voucher_number",
                cash["voucher_number"].clone(),
            )?;
            let mut candidates = candidates.iter().filter(|candidate| {
                field(candidate, "bank_account") == field(&cash, "bank_account")
                    && field(candidate, "entry_date") == field(&cash, "entry_date")
            });
            if candidates
                .next()
                .is_some_and(|candidate| field(candidate, "id") == cash_id)
                && candidates.next().is_none()
            {
                Ok(VerifiedLegacy)
            } else {
                Ok(NeedsReview("ambiguous_cash_entry"))
            }
        }
        _ => Ok(NeedsReview("inconsistent_posting")),
    }
}

fn prepayment_creation_review() -> StoreError {
    StoreError::Conflict(
        "This prepayment could not be verified. Review its journal and cash entry.".into(),
    )
}

fn prepayment_creation_receipt(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    id: &str,
) -> Result<Option<Value>, StoreError> {
    let mut receipt = match Records::new(graph, PREPAYMENT).get(scope, id) {
        Ok(receipt) => receipt,
        Err(StoreError::NotFound) => return Ok(None),
        Err(error) => return Err(error),
    };
    if inspect_prepayment_creation(graph, scope, &receipt)? != PrepaymentCreationEvidence::Verified
    {
        return Err(prepayment_creation_review());
    }

    // Recover the creation response even after releases have changed the register.
    if let Some(fields) = receipt.as_object_mut() {
        fields.remove("release_receipts");
        fields.remove("released_entry_id");
        fields.insert("released".into(), json!([]));
    }
    Ok(Some(receipt))
}

/// Recover a previously committed prepayment without changing balances.
pub fn committed_prepayment(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    payload: &Value,
) -> Result<Option<Value>, StoreError> {
    if !graph.supports_atomic_posting_receipts() {
        return Ok(None);
    }
    if field(payload, "reconciliation") == "restore_register" {
        return restored_prepayment_register(graph, scope, payload);
    }
    prepayment_creation_receipt(graph, scope, &prepayment_request_id(scope, payload)?)
}

/// `POST /prepayments`: money that has already left for something the business will use over several months.
pub fn record_prepayment(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    payload: &Value,
) -> Result<Value, StoreError> {
    if field(payload, "reconciliation") == "restore_register" {
        return restore_prepayment_register(graph, scope, payload);
    }
    let retry = if graph.supports_atomic_posting_receipts() {
        let id = prepayment_request_id(scope, payload)?;
        if let Some(saved) = prepayment_creation_receipt(graph, scope, &id)? {
            return Ok(saved);
        }
        Some(id)
    } else {
        None
    };
    let mut exact = payload.clone();
    if retry.is_some() {
        let amount = exact_input_amount(payload, "total_amount")?;
        if amount.is_zero() || amount.is_negative() {
            return Err(refused("A prepayment has to be more than nothing."));
        }
        exact["total_amount"] = json!(amount.to_string());
        if payload.get("exchange_rate").is_some_and(|rate| {
            !rate.is_null() && !rate.as_str().is_some_and(|text| text.trim().is_empty())
        }) {
            exact["exchange_rate"] =
                json!(exact_input_amount(payload, "exchange_rate")?.to_string());
        }
    }
    let (converted, document) = crate::document_currency::in_book_money(graph, scope, &exact)?;
    let payload = &converted;

    let reference = text(payload, "reference_number");
    if reference.trim().is_empty() {
        return Err(refused(
            "Give the prepayment a reference of your own, so the same one cannot be recorded twice.",
        ));
    }
    let total = positive(payload, "total_amount", "A prepayment")?;
    if retry.is_some() && total.round(2) != total {
        return Err(refused(
            "The prepayment cannot be allocated exactly at the schedule's cent precision.",
        ));
    }

    let months = text(payload, "months").trim().parse::<i64>().unwrap_or(0);
    if months < 1 {
        return Err(refused(
            "Say how many months the cover runs for, so each month can take its share.",
        ));
    }
    let held_in = text(payload, "paid_from");
    if held_in.trim().is_empty() {
        return Err(refused(
            "Say which cash or bank account the money left, so the payment is recorded where the money is kept.",
        ));
    }
    let money_account = text(payload, "money_account");
    if money_account.trim().is_empty() {
        return Err(refused(
            "Say which account in the chart the money sits in, so the payment is posted against it as well as recorded in the cash book.",
        ));
    }
    let prepaid = account_named(graph, scope, payload, "prepaid_account", "prepaid", "asset")?;
    let expense = cost_account(graph, scope, payload)?;
    if prepaid == expense {
        return Err(refused(
            "What is still to be used and what has been used cannot be the same account.",
        ));
    }
    let covered = cover_months(&text(payload, "covers_from"), months)?;
    let shares = share_out(&total, covered.len());
    if retry.is_some() && shares.iter().any(Money::is_zero) {
        return Err(refused(
            "The prepayment does not cover at least one cent per month.",
        ));
    }
    let schedule: Vec<Value> = covered
        .iter()
        .zip(shares.iter())
        .map(|(period, share)| json!({"period": period, "amount": wire(share)}))
        .collect();
    // the first month is the one the cover starts in, which is the day the money was paid for it
    let entry_date = periods::last_day_of(&covered[0])
        .ok_or_else(|| refused("That period does not read as a month."))?;
    must_be_open(graph, scope, &entry_date)?;
    let what = text(payload, "description");
    let note = if what.trim().is_empty() {
        format!("Prepaid {reference}")
    } else {
        format!("Prepaid {reference}: {what}")
    };
    let dated = json!({"entry_date": entry_date, "created_at": text(payload, "created_at")});
    let journal = post_payload(
        &dated,
        format!("Prepayments Journal: {reference}"),
        &reference,
        "PrepaymentsJournal",
        &prepaid,
        money_account.trim(),
        &total,
        &note,
    );
    let stated_total = text(payload, "document_total");
    let cash_amount = if stated_total.trim().is_empty() {
        total.to_fixed(6)
    } else {
        stated_total
    };
    // money that already left is recorded where the money the business holds is kept, in the same act as its double entry
    let cash_currency = match &document {
        Some(document) => document.currency.clone(),
        None => crate::document_currency::book_currency(graph, scope)?,
    };
    let (cash_amount, cash_rate) = if retry.is_some() {
        document
            .as_ref()
            .map(|document| (document.total.to_string(), document.rate.to_string()))
            .unwrap_or_else(|| (total.to_string(), "1".to_owned()))
    } else {
        (cash_amount, or_default(payload, "document_rate", "1"))
    };
    let cash_request = json!({
            "bank_account": held_in.trim(),
            "account_code": prepaid,
            "entry_date": entry_date,
            "voucher_number": reference,
            "description": note,
            // the figure that left the account, in the money it left in, exactly as it was paid
            "amount": cash_amount,
            "currency": cash_currency,
            "exchange_rate": cash_rate,
            "is_debit": false,
            "book_type": "payments",
            "status": "posted",
    });
    let mut receipt = json!({
            "reference_number": reference,
            "description": what,
            "total_amount": wire(&total),
            "months": months,
            "covers_from": text(payload, "covers_from"),
            "prepaid_account": prepaid,
            "expense_account": expense,
            "paid_from": held_in.trim(),
            "money_account": money_account.trim(),
            "schedule": schedule,
            "released": Vec::<String>::new(),
            "document_currency": text(payload, "document_currency"),
            "document_rate": text(payload, "document_rate"),
            "document_total": text(payload, "document_total"),
            "notes": text(payload, "notes"),
            "created_at": text(payload, "created_at"),
    });
    if let Some(id) = retry {
        if document.as_ref().is_some_and(|foreign| {
            [&foreign.rate, &foreign.total]
                .iter()
                .any(|figure| figure.round(WIRE_AMOUNT_SCALE) != **figure)
        }) {
            return Err(refused(
                "The foreign prepayment amount or rate cannot be stored exactly.",
            ));
        }
        let (cash, base) = cashbook::entry_fields(graph, scope, &cash_request)?;
        if base != total {
            return Err(refused("The converted cash payment cannot be allocated exactly at the schedule's cent precision."));
        }
        if document.is_none() {
            for name in ["document_currency", "document_rate", "document_total"] {
                receipt[name] = json!("");
            }
        }
        receipt["id"] = json!(id);
        let write = || {
            ledger_book::create_posting_with_receipt(
                graph,
                scope,
                &journal,
                PostingReceipt::Prepayment(ExpensePosting {
                    receipt: receipt.clone(),
                    cash: Some(cash.clone()),
                }),
            )
        };
        let result = match write() {
            Err(error) if vimbai_store::journal_tip_advanced(&error) => {
                if let Some(saved) = prepayment_creation_receipt(graph, scope, &id)? {
                    return Ok(saved);
                }
                write()
            }
            result => result,
        };
        return match result {
            Ok(saved) => Ok(saved),
            Err(error) => prepayment_creation_receipt(graph, scope, &id)?.ok_or(error),
        };
    }
    let entry = ledger_book::create_entry(graph, scope, &journal)?;
    let cash = cashbook::create_entry(graph, scope, &cash_request)?;
    receipt["journal_entry_id"] = entry["id"].clone();
    receipt["cash_entry_id"] = cash["id"].clone();
    remember(graph, scope, PREPAYMENT, receipt)
}

fn release_periods(prepayment: &Value) -> impl Iterator<Item = &str> {
    prepayment["released"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
}

fn scheduled_share<'a>(prepayment: &'a Value, period: &str) -> Option<&'a Value> {
    prepayment["schedule"]
        .as_array()?
        .iter()
        .find(|share| field(share, "period") == period)
}

fn release_reference(prepayment: &Value, period: &str) -> String {
    format!("PRE-{}-{period}", field(prepayment, "reference_number"))
}

fn release_review(period: &str) -> StoreError {
    StoreError::Conflict(format!("The release for {period} needs journal review."))
}

/// What is left after the released or reserved months. Legacy markers keep their months reserved.
fn prepayment_balance(mut prepayment: Value) -> Result<Value, StoreError> {
    let total = journal_amount(&prepayment, "total_amount")?;
    let released: std::collections::BTreeSet<_> = release_periods(&prepayment).collect();
    let mut used = Money::zero();
    for period in released {
        if let Some(share) = scheduled_share(&prepayment, period) {
            used = used.plus(&journal_amount(share, "amount")?);
        }
    }
    let left = total.minus(&used);
    prepayment["still_to_use"] = if left.round(2) == left {
        json!(left.to_fixed(2))
    } else {
        wire(&left)
    };
    Ok(prepayment)
}

fn release_journals(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    prepayment: &Value,
    period: &str,
) -> Result<Vec<Value>, StoreError> {
    Ok(graph
        .store_shared_where(
            JOURNAL_ENTRY,
            &scope.book_id,
            "reference_number",
            json!(release_reference(prepayment, period)),
        )?
        .into_iter()
        .filter(|entry| field(entry, "source_module") == "PrepaymentsJournal")
        .collect())
}

fn verified_release(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    prepayment: &Value,
    period: &str,
    persisted: Option<&Value>,
) -> Result<Value, StoreError> {
    let journal_id = if let Some(receipt) = persisted {
        field(receipt, "journal_entry_id").to_owned()
    } else {
        let journals = release_journals(graph, scope, prepayment, period)?;
        let [entry] = journals.as_slice() else {
            return Err(release_review(period));
        };
        let id = field(entry, "id");
        if release_periods(prepayment).last() == Some(period) {
            let latest = field(prepayment, "released_entry_id");
            if !latest.is_empty() && latest != id {
                return Err(release_review(period));
            }
        }
        id.to_owned()
    };
    if journal_id.is_empty() {
        return Err(release_review(period));
    }
    let journal = Records::new(graph, JOURNAL_ENTRY)
        .get_with_children(scope, &journal_id, JOURNAL_LINE)
        .map_err(|error| match error {
            StoreError::NotFound => release_review(period),
            other => other,
        })?;
    let lines = journal["lines"]
        .as_array()
        .ok_or_else(|| release_review(period))?;
    if !ledger_book::journal_stamp_matches(&journal) {
        return Err(release_review(period));
    }
    let mut receipt = vimbai_store::prepayment_release_receipt(prepayment, period, &journal, lines)
        .map_err(|_| release_review(period))?;
    if persisted.is_some_and(|saved| saved != &receipt) {
        return Err(release_review(period));
    }
    receipt["verification"] = json!(if persisted.is_some() {
        "verified"
    } else {
        "verified_legacy"
    });
    Ok(receipt)
}

fn prepayment_projection(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    mut prepayment: Value,
) -> Result<Value, StoreError> {
    if !graph.supports_atomic_posting_receipts() {
        return prepayment_balance(prepayment);
    }
    let mut history = std::collections::BTreeMap::new();
    for receipt in prepayment["release_receipts"]
        .as_array()
        .into_iter()
        .flatten()
    {
        let period = field(receipt, "period");
        // Duplicate markers reserve the month and require review.
        history
            .entry(period)
            .and_modify(|value| *value = Some(&Value::Null))
            .or_insert(Some(receipt));
    }
    for period in release_periods(&prepayment) {
        history.entry(period).or_insert(None);
    }
    let mut receipts = Vec::new();
    let mut reserved: Vec<_> = release_periods(&prepayment).map(str::to_owned).collect();
    for (period, saved) in history {
        if !reserved.iter().any(|month| month == period) {
            reserved.push(period.to_owned());
        }
        match verified_release(graph, scope, &prepayment, period, saved) {
            Ok(receipt) => receipts.push(receipt),
            Err(StoreError::Conflict(_)) => {
                receipts.push(json!({"period": period, "verification": "needs_review"}))
            }
            Err(error) => return Err(error),
        }
    }
    prepayment["released"] = json!(reserved);
    prepayment["release_receipts"] = json!(receipts);
    prepayment_balance(prepayment)
}

fn release_command(payload: &Value) -> Result<(&str, String), StoreError> {
    let id = field(payload, "prepayment_id").trim();
    if id.is_empty() {
        return Err(refused("Say which prepayment to release a month of."));
    }
    let period = periods::period_of(field(payload, "period"))
        .ok_or_else(|| refused("Say which month to release, as a period such as 2026-11."))?;
    Ok((id, period))
}

fn release_answer(mut projected: Value, period: &str) -> Result<Option<Value>, StoreError> {
    let receipt = projected["release_receipts"]
        .as_array()
        .into_iter()
        .flatten()
        .find(|row| field(row, "period") == period)
        .cloned();
    let Some(receipt) = receipt else {
        return Ok(None);
    };
    if field(&receipt, "verification") == "needs_review" {
        return Err(release_review(period));
    }
    projected["released_entry_id"] = receipt["journal_entry_id"].clone();
    projected["release_receipt"] = receipt;
    Ok(Some(projected))
}

/// Recover a committed monthly release through its verified per-period receipt.
pub fn committed_prepayment_release(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    payload: &Value,
) -> Result<Option<Value>, StoreError> {
    if !graph.supports_atomic_posting_receipts() {
        return Ok(None);
    }
    let (id, period) = release_command(payload)?;
    let prepayment = match Records::new(graph, PREPAYMENT).get(scope, id) {
        Ok(prepayment) => prepayment,
        Err(StoreError::NotFound) => return Ok(None),
        Err(error) => return Err(error),
    };
    release_answer(prepayment_projection(graph, scope, prepayment)?, &period)
}

/// `POST /prepayments/release`: one month's share of a prepayment leaves the asset and becomes a cost.
pub fn release_prepayment(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    payload: &Value,
) -> Result<Value, StoreError> {
    let (id, period) = release_command(payload)?;
    let held = Records::new(graph, PREPAYMENT);
    let prepayment = held.get(scope, id)?;
    let atomic = graph.supports_atomic_posting_receipts();
    if atomic {
        if let Some(receipt) = release_answer(
            prepayment_projection(graph, scope, prepayment.clone())?,
            &period,
        )? {
            return Ok(receipt);
        }
        if matches!(
            inspect_prepayment_creation(graph, scope, &prepayment)?,
            PrepaymentCreationEvidence::NeedsReview(_)
        ) {
            return Err(prepayment_creation_review());
        }
    } else if release_periods(&prepayment).any(|already| already == period) {
        return Err(refused(&format!(
            "{period} has already been released for this prepayment. Releasing it again would spend the same money twice."
        )));
    }
    let share = scheduled_share(&prepayment, &period).ok_or_else(|| {
        refused(&format!(
            "{period} is not one of the months this prepayment covers."
        ))
    })?;
    let amount = journal_amount(share, "amount")?;
    if amount.is_zero() || amount.is_negative() || amount.round(WIRE_AMOUNT_SCALE) != amount {
        return Err(refused(
            "The prepayment's scheduled amount cannot be posted exactly.",
        ));
    }
    let entry_date = periods::last_day_of(&period)
        .ok_or_else(|| refused("That period does not read as a month."))?;
    let reference = release_reference(&prepayment, &period);
    // the month is used up in the money that was paid, so the prepaid account comes to nothing at the end
    let paid_in = former_money_of_entry(graph, scope, field(&prepayment, "journal_entry_id"))?;
    let posting = post_payload(
        &json!({"entry_date": entry_date, "created_at": text(payload, "created_at"),
                RECORDED_IN: paid_in}),
        format!("Prepayments Journal: {reference}"),
        &reference,
        "PrepaymentsJournal",
        field(&prepayment, "expense_account"),
        field(&prepayment, "prepaid_account"),
        &amount,
        &format!(
            "{period} share of prepayment {}",
            field(&prepayment, "reference_number")
        ),
    );
    if atomic {
        // A journal with no receipt or legacy marker may be an interrupted old release.
        if !release_journals(graph, scope, &prepayment, &period)?.is_empty() {
            return committed_prepayment_release(graph, scope, payload)?
                .ok_or_else(|| release_review(&period));
        }
        let write = || {
            ledger_book::create_posting_with_receipt(
                graph,
                scope,
                &posting,
                PostingReceipt::PrepaymentRelease {
                    prepayment_id: id.to_owned(),
                    period: period.clone(),
                },
            )
        };
        let first = write();
        let result = match first {
            Err(error) if vimbai_store::journal_tip_advanced(&error) => {
                if let Some(receipt) = committed_prepayment_release(graph, scope, payload)? {
                    return Ok(receipt);
                }
                write()
            }
            other => other,
        };
        return match result {
            Ok(saved) => release_answer(prepayment_projection(graph, scope, saved)?, &period)?
                .ok_or_else(|| release_review(&period)),
            Err(error) => committed_prepayment_release(graph, scope, payload)?.ok_or(error),
        };
    }
    let entry = ledger_book::create_entry(graph, scope, &posting)?;
    let mut released: Vec<&str> = release_periods(&prepayment).collect();
    released.push(&period);
    prepayment_balance(held.update(
        scope,
        id,
        &json!({"released": released, "released_entry_id": entry["id"]}),
    )?)
}

fn unregistered_prepayment(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    header: &Value,
) -> Result<Option<Value>, StoreError> {
    let reference = field(header, "reference_number");
    let id = field(header, "id");
    if id.is_empty()
        || reference.is_empty()
        || field(header, "source_module") != "PrepaymentsJournal"
        || field(header, "status") != "posted"
        || !field(header, "reverses_entry_id").is_empty()
        || field(header, "description") != format!("Prepayments Journal: {reference}")
    {
        return Ok(None);
    }
    let journal = Records::new(graph, JOURNAL_ENTRY).get_with_children(scope, id, JOURNAL_LINE)?;
    let Some(lines) = journal["lines"].as_array() else {
        return Ok(None);
    };
    let note = format!("Prepaid {reference}");
    let prefix = format!("{note}: ");
    if lines.len() != 2
        || !lines.iter().all(|line| {
            let description = field(line, "description");
            description == note || description.starts_with(&prefix)
        })
    {
        return Ok(None);
    }
    for (property, value) in [("journal_entry_id", id), ("reference_number", reference)] {
        if !graph
            .store_shared_where(PREPAYMENT, &scope.book_id, property, json!(value))?
            .is_empty()
        {
            return Ok(None);
        }
    }
    let entry_date = field(&journal, "entry_date");
    let mut result = json!({
        "reference_number": reference, "journal_entry_id": id, "entry_date": entry_date,
        "verification": "needs_review", "reason": "unverified_journal",
    });
    if !ledger_book::journal_stamp_matches(&journal) {
        return Ok(Some(result));
    }
    let amounts = || {
        let first = (
            &lines[0],
            journal_amount(&lines[0], "debit")?,
            journal_amount(&lines[0], "credit")?,
        );
        let second = (
            &lines[1],
            journal_amount(&lines[1], "debit")?,
            journal_amount(&lines[1], "credit")?,
        );
        Ok::<_, StoreError>(if first.1.is_zero() {
            (second, first)
        } else {
            (first, second)
        })
    };
    let Ok(((debit, amount, debit_credit), (credit, credit_debit, credit_amount))) = amounts()
    else {
        return Ok(Some(result));
    };
    let prepaid = field(debit, "account_number");
    let money = field(credit, "account_number");
    if amount.is_zero()
        || amount.is_negative()
        || amount != credit_amount
        || !debit_credit.is_zero()
        || !credit_debit.is_zero()
        || prepaid.is_empty()
        || money.is_empty()
        || prepaid == money
    {
        return Ok(Some(result));
    }
    result["amount"] = json!(amount.to_string());
    result["reason"] = json!("missing_cash_entry");
    let candidates = graph.store_shared_where(
        CASH_ENTRY,
        &scope.book_id,
        "voucher_number",
        json!(reference),
    )?;
    let mut eligible = candidates.iter().filter(|cash| {
        let link = field(cash, "journal_entry_id");
        (link.is_empty() || link == id)
            && !field(cash, "bank_account").is_empty()
            && field(cash, "entry_date") == entry_date
            && field(cash, "account_code") == prepaid
            && field(cash, "status") == "posted"
            && field(cash, "book_type") == "payments"
            && cash.get("is_debit").and_then(Value::as_bool) == Some(false)
            && journal_amount(cash, "base_amount").is_ok_and(|base| base == amount)
    });
    if let Some(cash) = eligible.next() {
        if eligible.next().is_some() {
            result["reason"] = json!("ambiguous_cash_entries");
        } else {
            result["reason"] = json!("missing_register");
            result["cash_candidate_id"] = cash["id"].clone();
        }
    }
    Ok(Some(result))
}

fn unregistered_prepayment_cash(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    cash: &Value,
) -> Result<Option<Value>, StoreError> {
    let id = field(cash, "id");
    let reference = field(cash, "voucher_number");
    let date = field(cash, "entry_date");
    let Some(amount) = vimbai_store::prepayment_cash_amount(cash) else {
        return Ok(None);
    };
    for (property, value) in [("cash_entry_id", id), ("reference_number", reference)] {
        if !graph
            .store_shared_where(PREPAYMENT, &scope.book_id, property, json!(value))?
            .is_empty()
        {
            return Ok(None);
        }
    }
    let journal = Records::new(graph, JOURNAL_ENTRY);
    let link = field(cash, "journal_entry_id");
    if !link.is_empty() {
        match journal.get(scope, link) {
            Ok(_) => return Ok(None),
            Err(StoreError::NotFound) => {}
            Err(error) => return Err(error),
        }
    }
    let original_note = format!("Prepayments Journal: {reference}");
    if graph
        .store_shared_where(
            JOURNAL_ENTRY,
            &scope.book_id,
            "reference_number",
            json!(reference),
        )?
        .iter()
        .any(|entry| {
            field(entry, "source_module") == "PrepaymentsJournal"
                && field(entry, "status") == "posted"
                && field(entry, "reverses_entry_id").is_empty()
                && field(entry, "description") == original_note
        })
    {
        return Ok(None);
    }
    Ok(Some(json!({
        "reference_number": reference, "cash_entry_id": id, "entry_date": date,
        "amount": amount.to_string(), "verification": "needs_review", "reason": "cash_without_journal",
    })))
}

fn unregistered_prepayments(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    query: &Value,
    cash_only: bool,
) -> Result<Value, StoreError> {
    if !graph.supports_atomic_posting_receipts() {
        return Ok(json!({"items": [], "next_cursor": null, "supported": false}));
    }
    // Paginate the source records. Even a page with no findings may have a successor.
    let limit = vimbai_store::query::query_page(query, 100, 200).max(1);
    let cursor = text(query, "cursor");
    let kind = if cash_only { CASH_ENTRY } else { JOURNAL_ENTRY };
    let page = Records::new(graph, kind).list(&scope.clone().after(cursor), limit + 1)?;
    let mut items = Vec::new();
    for header in page.iter().take(limit) {
        let finding = if cash_only {
            unregistered_prepayment_cash(graph, scope, header)?
        } else {
            unregistered_prepayment(graph, scope, header)?
        };
        if let Some(finding) = finding {
            items.push(finding);
        }
    }
    let next = (page.len() > limit).then(|| field(&page[limit - 1], "id"));
    Ok(json!({"items": items, "next_cursor": next, "supported": true}))
}

struct PreparedRegisterPreview {
    response: Value,
    journal: Value,
    cash: Value,
}

/// Preview a missing register row from the original posting and an operator's proposed schedule.
fn preview_prepayment_register(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    query: &Value,
) -> Result<PreparedRegisterPreview, StoreError> {
    if !graph.supports_atomic_posting_receipts() {
        return Err(refused(
            "This store cannot verify historical prepayment evidence.",
        ));
    }
    let id = text(query, "journal_entry_id");
    if id.trim().is_empty() {
        return Err(refused("Select the original prepayment journal."));
    }
    let months = vimbai_store::query::query_number(query, "months", 0);
    if months < 1 {
        return Err(refused(
            "Supply the original number of months from the payment documents.",
        ));
    }
    let (period, entry_date) = month_of(query, "covers_from")?;
    let expense = cost_account(graph, scope, query)?;
    let journal =
        Records::new(graph, JOURNAL_ENTRY).get_with_children(scope, id.trim(), JOURNAL_LINE)?;
    let inconsistent = || {
        StoreError::Conflict(
        "The original journal and cash entry cannot support a register preview. Review the posting evidence.".into(),
    )
    };
    let finding = unregistered_prepayment(graph, scope, &journal)?.ok_or_else(inconsistent)?;
    if field(&finding, "reason") != "missing_register"
        || field(&journal, "entry_date") != entry_date
    {
        return Err(inconsistent());
    }
    if graph
        .store_shared_where(
            JOURNAL_ENTRY,
            &scope.book_id,
            "reverses_entry_id",
            journal["id"].clone(),
        )?
        .iter()
        .any(|entry| field(entry, "status") == "posted")
    {
        return Err(StoreError::Conflict("The original prepayment journal has a posted reversal. Review the correction before rebuilding its register.".into()));
    }

    let cash_id = field(&finding, "cash_candidate_id");
    let cash = Records::new(graph, CASH_ENTRY).get(scope, cash_id)?;
    let amount = journal_amount(&finding, "amount")?;
    if amount.round(2) != amount
        || vimbai_store::prepayment_cash_amount(&cash).as_ref() != Some(&amount)
    {
        return Err(inconsistent());
    }
    let Some(lines) = journal["lines"].as_array() else {
        return Err(inconsistent());
    };
    let [first, second] = lines.as_slice() else {
        return Err(inconsistent());
    };
    let (debit, credit) = if journal_amount(first, "debit")?.is_zero() {
        (second, first)
    } else {
        (first, second)
    };
    let prepaid = field(debit, "account_number");
    if expense == prepaid {
        return Err(refused(
            "Choose an expense account distinct from the prepaid asset.",
        ));
    }
    let draft = json!({
        "reference_number": journal["reference_number"],
        "journal_entry_id": journal["id"],
        "cash_entry_id": cash["id"],
        "total_amount": wire(&amount),
        "prepaid_account": prepaid,
        "money_account": field(credit, "account_number"),
        "paid_from": field(&cash, "bank_account"),
        "expense_account": expense,
        "covers_from": period,
        "months": months,
    });
    if !ledger_book::journal_stamp_matches(&journal)
        || vimbai_store::verify_prepayment_creation(&draft, &cash, &journal, lines).is_err()
    {
        return Err(inconsistent());
    }
    let covered = cover_months(&period, months)?;
    let shares = share_out(&amount, covered.len());
    if shares.iter().any(Money::is_zero) {
        return Err(refused(
            "The prepayment does not cover at least one cent per month.",
        ));
    }
    let schedule = covered
        .iter()
        .zip(&shares)
        .map(|(month, amount)| {
            Ok(json!({
                "period": month,
                "amount": wire(amount),
                "has_release_journal": !release_journals(graph, scope, &draft, month)?.is_empty(),
            }))
        })
        .collect::<Result<Vec<_>, StoreError>>()?;
    let mut response = json!({
        "status": "draft",
        "posting_date": entry_date,
        "register": draft,
        "schedule": schedule,
    });
    let token = vimbai_ledger_core::hash_chain::genesis_stamp(
        &json!({"version": "prepayment-register-restore-v1", "book": scope.book_id,
            "preview": response, "journal": journal, "cash": cash}),
    )
    .map_err(|_| refused("Could not identify this register preview."))?;
    response["restore_token"] = json!(token);
    Ok(PreparedRegisterPreview {
        response,
        journal,
        cash,
    })
}

fn restore_register_id(scope: &BookScope, payload: &Value) -> Result<String, StoreError> {
    let journal = field(payload, "journal_entry_id").trim();
    if journal.is_empty() || field(payload, "restore_token").is_empty() {
        return Err(refused("Review the register preview before restoring it."));
    }
    vimbai_ledger_core::hash_chain::genesis_stamp(
        &json!({"version": "restored-prepayment-v1", "book": scope.book_id, "journal": journal}),
    )
    .map_err(|_| refused("Could not identify this register restoration."))
}

fn restored_prepayment_register(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    payload: &Value,
) -> Result<Option<Value>, StoreError> {
    let id = restore_register_id(scope, payload)?;
    let mut receipt = match Records::new(graph, PREPAYMENT).get(scope, &id) {
        Ok(receipt) => receipt,
        Err(StoreError::NotFound) => return Ok(None),
        Err(error) => return Err(error),
    };
    if field(&receipt, "restore_token") != field(payload, "restore_token")
        || receipt["months"].as_i64()
            != Some(vimbai_store::query::query_number(payload, "months", 0))
        || periods::period_of(field(payload, "covers_from")).as_deref()
            != Some(field(&receipt, "covers_from"))
        || field(payload, "expense_account").trim() != field(&receipt, "expense_account")
    {
        return Err(StoreError::Conflict(
            "This journal already has a different restored register.".into(),
        ));
    }
    if let Some(fields) = receipt.as_object_mut() {
        fields.remove("release_receipts");
        fields.remove("released_entry_id");
        fields.insert("released".into(), json!([]));
    }
    Ok(Some(receipt))
}

fn restore_prepayment_register(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    payload: &Value,
) -> Result<Value, StoreError> {
    if !graph.supports_atomic_posting_receipts() {
        return Err(refused("This store cannot restore a register atomically."));
    }
    let id = restore_register_id(scope, payload)?;
    if let Some(receipt) = restored_prepayment_register(graph, scope, payload)? {
        return Ok(receipt);
    }
    let plan = match preview_prepayment_register(graph, scope, payload) {
        Ok(plan) => plan,
        Err(error) => return restored_prepayment_register(graph, scope, payload)?.ok_or(error),
    };
    let token = field(payload, "restore_token");
    if field(&plan.response, "restore_token") != token {
        return Err(StoreError::Conflict(
            "The prepayment evidence changed. Review an updated preview.".into(),
        ));
    }
    let mut receipt = plan.response["register"].clone();
    let schedule = plan.response["schedule"]
        .as_array()
        .ok_or_else(|| refused("This register preview has no schedule."))?;
    if schedule
        .iter()
        .any(|share| share["has_release_journal"] == true)
    {
        return Err(StoreError::Conflict("This prepayment has existing release journals. Reconcile them before restoring the register.".into()));
    }
    receipt["id"] = json!(id);
    receipt["restore_token"] = json!(token);
    receipt["released"] = json!([]);
    receipt["schedule"] = json!(schedule
        .iter()
        .map(|share| json!({"period": share["period"], "amount": share["amount"]}))
        .collect::<Vec<_>>());
    let repair = vimbai_store::PrepaymentRegisterRestore {
        receipt,
        journal: plan.journal,
        cash: plan.cash,
    };
    match Records::new(graph, PREPAYMENT).restore_prepayment_register(scope, repair) {
        Ok(saved) => Ok(saved),
        Err(error) => restored_prepayment_register(graph, scope, payload)?.ok_or(error),
    }
}

/// `GET /prepayments`: what has been paid in advance, with what is still to be used on each.
pub fn list_prepayments<G: Graph + ?Sized>(
    graph: &G,
    scope: &BookScope,
    query: &Value,
) -> Result<Value, StoreError> {
    match field(query, "reconciliation") {
        "unregistered" => return unregistered_prepayments(graph, scope, query, false),
        "cash_only" => return unregistered_prepayments(graph, scope, query, true),
        "register_preview" => return Ok(preview_prepayment_register(graph, scope, query)?.response),
        _ => {}
    }
    let account = text(query, "expense_account");
    let rows = Records::new(graph, PREPAYMENT)
        .all_or_page(scope, 5000)?
        .into_iter()
        .filter(|row| account.trim().is_empty() || field(row, "expense_account") == account.trim())
        .map(|mut row| {
            if graph.supports_atomic_posting_receipts() {
                row["creation_evidence"] =
                    inspect_prepayment_creation(graph, scope, &row)?.to_value();
            }
            prepayment_projection(graph, scope, row)
        })
        .collect::<Result<Vec<_>, _>>()?;
    posted_with_journals(
        graph,
        scope,
        rows,
        &[
            "total_amount",
            "still_to_use",
            "schedule.amount",
            "release_receipts.amount",
        ],
    )
    .map(Value::Array)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use vimbai_store::fake::MemoryGraph;
    use vimbai_store::read::money;

    fn scope() -> BookScope {
        BookScope::new("user-1", "book-1")
    }

    fn business() -> (MemoryGraph, BookScope) {
        let graph = MemoryGraph::new();
        let scope = scope();
        crate::chart::seed_opening_chart(&graph, &scope, "business").expect("a chart");
        (graph, scope)
    }

    fn lines(graph: &MemoryGraph, scope: &BookScope, entry_id: &str) -> Vec<Value> {
        crate::ledger_book::get_entry(graph, scope, entry_id).expect("the entry")["lines"]
            .as_array()
            .cloned()
            .expect("lines")
    }

    fn line(lines: &[Value], account: &str) -> Value {
        lines
            .iter()
            .find(|one| field(one, "account_number") == account)
            .unwrap_or_else(|| panic!("no line on {account}"))
            .clone()
    }

    fn debit(lines: &[Value], account: &str) -> Money {
        money(&line(lines, account), "debit").expect("a debit")
    }

    fn credit(lines: &[Value], account: &str) -> Money {
        money(&line(lines, account), "credit").expect("a credit")
    }

    fn amount(text: &str) -> Money {
        Money::parse(text).expect("an amount")
    }

    fn cash_account(graph: &MemoryGraph, scope: &BookScope) -> String {
        let cash = cashbook::create_account(
            graph,
            scope,
            &json!({"account_name": "Bank", "account_type": "bank",
                    "opening_balance": "5000.00", "currency": "USD"}),
        )
        .expect("a bank account");
        field(&cash, "id").to_string()
    }

    // ---- accruals ----

    /// The month carries the cost and owes it: nothing has been billed, so nothing is paid, and the cost is an expense
    /// with a liability standing in its place.
    #[test]
    fn a_cover_whose_months_round_up_is_still_shared_out_exactly() {
        // 16.666... rounds up, so twelve months at the nearest cent would come to four cents more than was paid
        let total = Money::parse("200.00").expect("an amount");
        let shares = share_out(&total, 12);
        assert_eq!(Money::sum(&shares), total);
        assert_eq!(shares[0].to_fixed(2), "16.67");
        assert_eq!(shares[11].to_fixed(2), "16.66");
    }

    #[test]
    fn an_accrual_charges_the_month_and_owes_the_cost() {
        let (graph, scope) = business();
        let accrual = record_accrual(
            &graph,
            &scope,
            &json!({"period": "2026-11", "amount": "480.00",
                    "expense_account": "6100", "description": "Electricity"}),
        )
        .expect("accrued");

        assert_eq!(field(&accrual, "period"), "2026-11");
        let entry_id = field(&accrual, "journal_entry_id").to_string();
        let posted = lines(&graph, &scope, &entry_id);
        assert_eq!(debit(&posted, "6100"), amount("480.00"));
        assert_eq!(credit(&posted, "2200"), amount("480.00"));
        // dated in the month it belongs to, because that is the month whose profit it changes
        let entry = crate::ledger_book::get_entry(&graph, &scope, &entry_id).expect("entry");
        assert_eq!(field(&entry, "entry_date"), "2026-11-30");
    }

    /// The estimate is taken back by a reversing entry, not by an edit: the month stays as it was believed, the reversal
    /// undoes it, and the two together leave nothing behind.
    #[test]
    fn reversing_an_accrual_undoes_it_without_editing_it() {
        let (graph, scope) = business();
        let accrual = record_accrual(
            &graph,
            &scope,
            &json!({"period": "2026-11", "amount": "480.00", "expense_account": "6100"}),
        )
        .expect("accrued");
        let reversed = reverse_accrual(
            &graph,
            &scope,
            &json!({"accrual_id": field(&accrual, "id")}),
        )
        .expect("reversed");

        // the reversal is dated at the start of the next month, so November keeps its estimate and December is clean
        assert_eq!(field(&reversed, "reversed_on"), "2026-12-01");
        let reversal_id = field(&reversed, "reversal_entry_id").to_string();
        let posted = lines(&graph, &scope, &reversal_id);
        assert_eq!(credit(&posted, "6100"), amount("480.00"));
        assert_eq!(debit(&posted, "2200"), amount("480.00"));
        let entry = crate::ledger_book::get_entry(&graph, &scope, &reversal_id).expect("entry");
        assert_eq!(
            field(&entry, "reverses_entry_id"),
            field(&accrual, "journal_entry_id")
        );
    }

    #[test]
    fn the_same_estimate_cannot_be_taken_back_twice() {
        let (graph, scope) = business();
        let accrual = record_accrual(
            &graph,
            &scope,
            &json!({"period": "2026-11", "amount": "480.00", "expense_account": "6100"}),
        )
        .expect("accrued");
        reverse_accrual(
            &graph,
            &scope,
            &json!({"accrual_id": field(&accrual, "id")}),
        )
        .expect("reversed");
        let again = reverse_accrual(
            &graph,
            &scope,
            &json!({"accrual_id": field(&accrual, "id")}),
        )
        .expect_err("already reversed");
        assert!(format!("{again}").contains("already been reversed"));
    }

    /// A month is charged once for one cost: the reference says which month and which cost, so a second press is refused
    /// by the ledger rather than doubling the estimate.
    #[test]
    fn the_same_month_of_the_same_cost_cannot_be_accrued_twice() {
        let (graph, scope) = business();
        let payload = json!({"period": "2026-11", "amount": "480.00", "expense_account": "6100"});
        record_accrual(&graph, &scope, &payload).expect("accrued");
        let again = record_accrual(&graph, &scope, &payload).expect_err("a second estimate");
        assert!(format!("{again}").contains("already exists"));
    }

    #[test]
    fn an_accrual_of_nothing_and_a_missing_month_are_refused() {
        let (graph, scope) = business();
        let nothing = record_accrual(
            &graph,
            &scope,
            &json!({"period": "2026-11", "amount": "0", "expense_account": "6100"}),
        )
        .expect_err("nothing");
        assert!(format!("{nothing}").contains("more than nothing"));

        let no_month = record_accrual(
            &graph,
            &scope,
            &json!({"period": "November", "amount": "10.00", "expense_account": "6100"}),
        )
        .expect_err("not a month");
        assert!(format!("{no_month}").contains("as a period such as"));
    }

    #[test]
    fn a_closed_month_is_refused_for_an_accrual() {
        let (graph, scope) = business();
        periods::close_period(
            &graph,
            &scope,
            &json!({"period": "2026-11", "closes_on": "2026-11-30"}),
        )
        .expect("closed");
        let refused = record_accrual(
            &graph,
            &scope,
            &json!({"period": "2026-11", "amount": "10.00", "expense_account": "6100"}),
        )
        .expect_err("closed month");
        assert!(format!("{refused}").contains("2026-11"));
    }

    #[test]
    fn a_book_without_an_accrual_account_opens_one_marked_provisional() {
        let graph = MemoryGraph::new();
        let scope = scope();
        crate::chart::seed_opening_chart(&graph, &scope, "personal").expect("a chart");
        let accrued = record_accrual(
            &graph,
            &scope,
            &json!({"period": "2026-11", "amount": "10.00", "expense_account": "6400"}),
        )
        .expect("the accrued account is opened, not asked for (ADR-015)");
        assert_eq!(accrued["accrued_account"], json!("2200"));
        let opened = crate::ledger_book::get_account(&graph, &scope, "2200").expect("opened");
        assert_eq!(opened["provisional"], json!(true));
        assert_eq!(opened["account_type"], json!("liability"));
    }

    // ---- prepayments ----

    fn a_year_of_insurance(graph: &MemoryGraph, scope: &BookScope, cash: &str) -> Value {
        record_prepayment(
            graph,
            scope,
            &json!({"reference_number": "INS-1", "total_amount": "1200.00", "months": "12",
                    "covers_from": "2026-01", "paid_from": cash, "money_account": "1010",
                    "expense_account": "6300", "description": "Insurance"}),
        )
        .expect("prepaid")
    }

    /// Money paid for a year is an asset, not January's cost: it leaves the bank and sits as something not yet used.
    #[test]
    fn a_year_paid_up_front_is_an_asset_and_the_money_is_recorded_leaving() {
        let (graph, scope) = business();
        let cash = cash_account(&graph, &scope);
        let prepayment = a_year_of_insurance(&graph, &scope, &cash);

        let entry_id = field(&prepayment, "journal_entry_id").to_string();
        let posted = lines(&graph, &scope, &entry_id);
        assert_eq!(debit(&posted, "1300"), amount("1200.00"));
        assert_eq!(credit(&posted, "1010"), amount("1200.00"));
        // the money already left, so the cash book says so in the same act
        assert!(!field(&prepayment, "cash_entry_id").is_empty());
        assert_eq!(field(&prepayment, "still_to_use"), "");
    }

    /// Each month takes its share, and the shares add back to what was paid exactly: a year of 1,000.00 is not twelve
    /// times 83.33.
    #[test]
    fn the_months_are_split_exactly_and_add_back_to_what_was_paid() {
        let (graph, scope) = business();
        let cash = cash_account(&graph, &scope);
        let prepayment = record_prepayment(
            &graph,
            &scope,
            &json!({"reference_number": "INS-2", "total_amount": "1000.00", "months": "12",
                    "covers_from": "2026-01", "paid_from": cash, "money_account": "1010",
                    "expense_account": "6300"}),
        )
        .expect("prepaid");

        let schedule = prepayment["schedule"].as_array().expect("a schedule");
        assert_eq!(schedule.len(), 12);
        let mut total = Money::zero();
        for row in schedule {
            total =
                total.plus(&vimbai_store::amounts::stored_amount(row, "amount").expect("a share"));
        }
        assert_eq!(total, amount("1000.00"));
        // the odd cent goes to the earliest months rather than leaving a fraction nobody can spend
        assert_eq!(
            vimbai_store::amounts::stored_amount(&schedule[0], "amount").expect("a share"),
            amount("83.34")
        );
        assert_eq!(
            vimbai_store::amounts::stored_amount(&schedule[11], "amount").expect("a share"),
            amount("83.33")
        );
    }

    /// Releasing a month turns that month's share from something not yet used into a cost, and what is left of the
    /// prepayment goes down by exactly that much.
    #[test]
    fn releasing_a_month_makes_its_share_a_cost() {
        let (graph, scope) = business();
        let cash = cash_account(&graph, &scope);
        let prepayment = a_year_of_insurance(&graph, &scope, &cash);

        let released = release_prepayment(
            &graph,
            &scope,
            &json!({"prepayment_id": field(&prepayment, "id"), "period": "2026-02"}),
        )
        .expect("released");

        assert_eq!(field(&released, "still_to_use"), "1100.00");
        let entry_id = field(&released, "released_entry_id").to_string();
        let posted = lines(&graph, &scope, &entry_id);
        assert_eq!(debit(&posted, "6300"), amount("100.00"));
        assert_eq!(credit(&posted, "1300"), amount("100.00"));
        let entry = crate::ledger_book::get_entry(&graph, &scope, &entry_id).expect("entry");
        assert_eq!(field(&entry, "entry_date"), "2026-02-28");
    }

    #[test]
    fn the_same_month_cannot_be_released_twice() {
        let (graph, scope) = business();
        let cash = cash_account(&graph, &scope);
        let prepayment = a_year_of_insurance(&graph, &scope, &cash);
        release_prepayment(
            &graph,
            &scope,
            &json!({"prepayment_id": field(&prepayment, "id"), "period": "2026-01"}),
        )
        .expect("released");
        let again = release_prepayment(
            &graph,
            &scope,
            &json!({"prepayment_id": field(&prepayment, "id"), "period": "2026-01"}),
        )
        .expect_err("already released");
        assert!(format!("{again}").contains("already been released"));
    }

    /// A month the cover does not run to has nothing of it to release, and the answer says so rather than spending the
    /// asset in a month it does not belong to.
    #[test]
    fn a_month_outside_the_cover_has_nothing_to_release() {
        let (graph, scope) = business();
        let cash = cash_account(&graph, &scope);
        let prepayment = a_year_of_insurance(&graph, &scope, &cash);
        let refused = release_prepayment(
            &graph,
            &scope,
            &json!({"prepayment_id": field(&prepayment, "id"), "period": "2027-03"}),
        )
        .expect_err("outside the cover");
        assert!(format!("{refused}").contains("not one of the months"));
    }

    #[test]
    fn a_prepayment_without_months_or_a_reference_is_refused() {
        let (graph, scope) = business();
        let cash = cash_account(&graph, &scope);
        let no_months = record_prepayment(
            &graph,
            &scope,
            &json!({"reference_number": "INS-3", "total_amount": "1200.00", "covers_from": "2026-01",
                    "paid_from": cash, "money_account": "1010", "expense_account": "6300"}),
        )
        .expect_err("no months");
        assert!(format!("{no_months}").contains("how many months"));

        let no_reference = record_prepayment(
            &graph,
            &scope,
            &json!({"total_amount": "1200.00", "months": "12", "covers_from": "2026-01",
                    "paid_from": cash, "money_account": "1010", "expense_account": "6300"}),
        )
        .expect_err("no reference");
        assert!(format!("{no_reference}").contains("reference of your own"));
    }

    /// What is still to be used is stated on each prepayment, so a Book can see what it has paid for and not yet had.
    #[test]
    fn what_is_still_to_be_used_is_stated_on_each_prepayment() {
        let (graph, scope) = business();
        let cash = cash_account(&graph, &scope);
        let prepayment = a_year_of_insurance(&graph, &scope, &cash);
        release_prepayment(
            &graph,
            &scope,
            &json!({"prepayment_id": field(&prepayment, "id"), "period": "2026-01"}),
        )
        .expect("released");

        let listed = list_prepayments(&graph, &scope, &json!({})).expect("listed");
        assert_eq!(listed.as_array().expect("a list").len(), 1);
        assert_eq!(field(&listed[0], "still_to_use"), "1100.00");

        let accruals = list_accruals(&graph, &scope, &json!({})).expect("listed");
        assert!(accruals.as_array().expect("a list").is_empty());
    }
}
