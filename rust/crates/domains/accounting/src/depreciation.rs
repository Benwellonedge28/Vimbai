//! The depreciation journal: the wear on what the business owns, reaching the ledger.
//!
//! Everything a business keeps rather than sells - a vehicle, a fridge, a laptop, a machine - loses value as it is used, and
//! that loss is a cost of trading. It is a cost with no money behind it: nothing leaves the bank in the month the fridge
//! ages. So it cannot go through the cash book, and it is not a bill anybody will send.
//!
//! The register already exists and already does the arithmetic: `crates/domains/assets` holds the asset, its cost, its life
//! and its salvage value, and records one row per month per asset with the charge and the accumulated figure. What it never
//! did was reach the books, so a Book's profit included no wear at all and its assets were carried at what they cost on the
//! day they were bought. This journal is the missing half: it takes the rows the register recorded and posts them.
//!
//! Kept here rather than computed again, deliberately:
//!
//! * the charge is read from the register's own row. Computing it a second time in the ledger would give two arithmetics
//!   for one figure, and the day they disagree nobody can say which one the books meant;
//! * a month is posted once. The row carries the id of the entry that posted it, so a second run of the same month finds
//!   nothing left to post rather than charging the wear twice;
//! * the charge goes to a depreciation expense account and the same amount to accumulated depreciation, which is a
//!   contra-asset: the thing stays in the books at what it cost, and what has been used up is kept beside it, so a reader
//!   can see both the cost and the wear;
//! * a closed month is not written into. The charge belongs in the month that is still open.
//!
//! Vimbai does not move money: depreciation is the one journal where there is no money to move.

use serde_json::{json, Value};
use vimbai_books::configuration::figures::{kept, money_of, turned, RECORDED_IN};
use vimbai_books::configuration::revisions::CurrencyHistory;
use vimbai_common::Money;
use vimbai_store::amounts::WIRE_AMOUNT_SCALE;
use vimbai_store::read::{field, journal_amount, money, refused, text};
use vimbai_store::{
    BookScope, Graph, PostingReceipt, Records, StoreError, DEPRECIATION_ENTRY, FIXED_ASSET,
    JOURNAL_ENTRY, JOURNAL_LINE,
};

use crate::periods;
use crate::subsidiary_journals::account_for_purpose;
use crate::subsidiary_journals::post_payload;

/// The account the charge is a cost of, and the account that holds the wear.
///
/// A Book numbers its own chart, so neither is guessed from a number. A caller may name them; otherwise the chart's own
/// names are read, and a Book that has neither has the pair opened for it (ADR-015).
struct Accounts {
    expense: String,
    accumulated: String,
}

fn accounts_for<G: Graph + ?Sized>(
    graph: &G,
    scope: &BookScope,
    payload: &Value,
) -> Result<Accounts, StoreError> {
    // The cost of the wear and the wear itself are two purposes, not one word told apart by account type: a Book that
    // renames either keeps posting to the right side.
    let expense = account_or_open(
        graph,
        scope,
        &text(payload, "expense_account"),
        "depreciation_expense",
        "expense",
    )?;
    let accumulated = account_or_open(
        graph,
        scope,
        &text(payload, "accumulated_account"),
        "accumulated_depreciation",
        "asset",
    )?;
    if expense == accumulated {
        return Err(refused(
            "What has been used up is kept apart from what it cost the business, so the charge and the wear cannot be the same account.",
        ));
    }
    Ok(Accounts {
        expense,
        accumulated,
    })
}

/// The account for a purpose, opened when the Book has none. An account the caller named is never replaced by another.
fn account_or_open<G: Graph + ?Sized>(
    graph: &G,
    scope: &BookScope,
    named: &str,
    purpose: &str,
    kind: &str,
) -> Result<String, StoreError> {
    match account_for_purpose(graph, scope, named, purpose, kind) {
        Err(StoreError::Invalid(reason)) if named.trim().is_empty() => {
            crate::chart::open_for_purpose(graph, scope, purpose)?
                .ok_or(StoreError::Invalid(reason))
        }
        found => found,
    }
}

/// What the register calls its assets, so a charge can be spoken about as the thing it belongs to rather than by an id
/// nobody recognises.
///
/// The register owns the name; this only reads it, so there is one place a thing is named.
fn asset_names<G: Graph + ?Sized>(
    graph: &G,
    scope: &BookScope,
) -> Result<Vec<(String, String)>, StoreError> {
    Ok(Records::new(graph, FIXED_ASSET)
        .list(scope, 1000)?
        .iter()
        .map(|asset| {
            (
                field(asset, "id").to_string(),
                field(asset, "asset_name").to_string(),
            )
        })
        .collect())
}

/// The same row with the name of the thing it is about.
fn with_asset_name(mut row: Value, names: &[(String, String)]) -> Value {
    let id = field(&row, "asset_id").to_string();
    let named = names
        .iter()
        .find(|(asset, _)| *asset == id)
        .map(|(_, name)| name.clone())
        .unwrap_or_default();
    if let Some(object) = row.as_object_mut() {
        object.insert("asset_name".to_string(), json!(named));
    }
    row
}

/// The recorded charges in a period, in stable asset and row order.
pub fn rows_for<G: Graph + ?Sized>(
    graph: &G,
    scope: &BookScope,
    period: &str,
) -> Result<Vec<Value>, StoreError> {
    let mut rows: Vec<Value> = if graph.supports_atomic_posting_receipts() {
        graph.store_shared_where(DEPRECIATION_ENTRY, &scope.book_id, "period", json!(period))?
    } else {
        Records::new(graph, DEPRECIATION_ENTRY)
            .all_or_page(scope, 5000)?
            .into_iter()
            .filter(|row| field(row, "period") == period)
            .collect()
    };
    rows.sort_by(|one, two| {
        field(one, "asset_id")
            .cmp(field(two, "asset_id"))
            .then_with(|| field(one, "id").cmp(field(two, "id")))
    });
    Ok(rows)
}

/// Whether a recorded charge still has to reach the ledger. A charge of nothing never does: there is no cost to post.
pub fn is_waiting(row: &Value) -> Result<bool, StoreError> {
    Ok(field(row, "journal_entry_id").trim().is_empty()
        && !journal_amount(row, "depreciation_amount")?.is_zero())
}

fn posted_row<G: Graph + ?Sized>(
    graph: &G,
    scope: &BookScope,
    row: &Value,
    entry_date: &str,
    expense: &str,
    accumulated: &str,
) -> Result<Option<Value>, StoreError> {
    let id = field(row, "journal_entry_id");
    if id.is_empty() {
        return Ok(None);
    }
    let needs_review = || {
        StoreError::Conflict("The depreciation register link could not be verified. Review the journal before posting.".into())
    };
    let entry = match Records::new(graph, JOURNAL_ENTRY).get_with_children(scope, id, JOURNAL_LINE)
    {
        Ok(entry) => entry,
        Err(StoreError::NotFound) => return Err(needs_review()),
        Err(error) => return Err(error),
    };
    let reference = format!("DEP-{}-{}", field(row, "asset_id"), field(row, "period"));
    let amount = journal_amount(row, "depreciation_amount")?;
    if amount.is_zero()
        || amount.is_negative()
        || field(&entry, "reference_number") != reference
        || field(&entry, "source_module") != "Depreciation"
        || field(&entry, "status") != "posted"
        || field(&entry, "entry_date") != entry_date
        || !crate::ledger_book::journal_stamp_matches(&entry)
    {
        return Err(needs_review());
    }
    let Some([first, second]) = entry["lines"].as_array().map(Vec::as_slice) else {
        return Err(needs_review());
    };
    let (debit, credit) = if journal_amount(first, "credit")?.is_zero() {
        (first, second)
    } else {
        (second, first)
    };
    let debit_account = field(debit, "account_number");
    let credit_account = field(credit, "account_number");
    if debit_account.is_empty()
        || credit_account.is_empty()
        || debit_account == credit_account
        || journal_amount(debit, "debit")? != amount
        || journal_amount(credit, "credit")? != amount
        || !journal_amount(debit, "credit")?.is_zero()
        || !journal_amount(credit, "debit")?.is_zero()
    {
        return Err(needs_review());
    }
    if (!expense.is_empty() && debit_account != expense)
        || (!accumulated.is_empty() && credit_account != accumulated)
    {
        return Err(StoreError::Conflict(
            "The depreciation was already posted with different accounts.".into(),
        ));
    }
    Ok(Some(row.clone()))
}

enum PostingOutcome {
    Committed(Value),
    AlreadyPosted(Value),
}

/// Post a fresh register snapshot or recover a posting won by another writer.
fn post_row<G: Graph + ?Sized>(
    graph: &G,
    scope: &BookScope,
    row: &Value,
    accounts: &Accounts,
    entry_date: &str,
    created_at: &str,
) -> Result<PostingOutcome, StoreError> {
    let row_id = field(row, "id").to_string();
    let asset_id = field(row, "asset_id").to_string();
    let period = field(row, "period").to_string();
    let amount = journal_amount(row, "depreciation_amount")?;
    if amount.is_zero() || amount.is_negative() {
        return Err(refused(
            "That month's depreciation is nothing, so there is no charge to post.",
        ));
    }
    if amount.round(WIRE_AMOUNT_SCALE) != amount {
        return Err(refused(
            "The depreciation charge exceeds the journal's supported decimal precision.",
        ));
    }
    let reference = format!("DEP-{asset_id}-{period}");
    let entry = post_payload(
        // a month worked out before the Book changed its money is posted in the money it was worked out in
        &json!({"entry_date": entry_date, "created_at": created_at,
                RECORDED_IN: money_of(&CurrencyHistory::read(graph, scope)?, row)}),
        format!("Depreciation for {period}"),
        &reference,
        "Depreciation",
        &accounts.expense,
        &accounts.accumulated,
        &amount,
        &format!("{period} wear"),
    );
    if graph.supports_atomic_posting_receipts() {
        match crate::ledger_book::create_posting_with_receipt(
            graph,
            scope,
            &entry,
            PostingReceipt::Depreciation(row.clone()),
        ) {
            Ok(stamped) => return Ok(PostingOutcome::Committed(stamped)),
            Err(error) => {
                let current = Records::new(graph, DEPRECIATION_ENTRY).get(scope, &row_id)?;
                if let Some(committed) = posted_row(
                    graph,
                    scope,
                    &current,
                    entry_date,
                    &accounts.expense,
                    &accounts.accumulated,
                )? {
                    return Ok(PostingOutcome::AlreadyPosted(committed));
                }
                return Err(error);
            }
        }
    }
    let posted = crate::ledger_book::create_entry(graph, scope, &entry)?;
    let entry_id = field(&posted, "id");
    // the row keeps the entry that posted it, which is what stops a second run posting the same month again
    let stamped = Records::new(graph, DEPRECIATION_ENTRY).update(
        scope,
        &row_id,
        &json!({"journal_entry_id": entry_id}),
    )?;
    Ok(PostingOutcome::Committed(stamped))
}

/// An interrupted batch carries the rows it committed before the first failure.
#[derive(Debug)]
pub struct MonthPostingError {
    pub source: StoreError,
    pub progress: Option<Value>,
}

impl std::fmt::Display for MonthPostingError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.source.fmt(formatter)
    }
}

impl From<StoreError> for MonthPostingError {
    fn from(source: StoreError) -> Self {
        Self {
            source,
            progress: None,
        }
    }
}

/// Post a month's depreciation from the register.
///
/// The month is stated as `2026-11`. Every row the register recorded for that month that no entry has posted yet is
/// posted, one entry each, so a Book can see which asset each charge belongs to rather than one lump nobody can unpick.
pub fn post_month<G: Graph + ?Sized>(
    graph: &G,
    scope: &BookScope,
    payload: &Value,
) -> Result<Value, MonthPostingError> {
    let period = text(payload, "period");
    let Some(period) = periods::period_of(&period) else {
        return Err(refused(
            "Say which month to post depreciation for, as a period such as 2026-11.",
        )
        .into());
    };
    let Some(entry_date) = periods::last_day_of(&period) else {
        return Err(refused("That period does not read as a month.").into());
    };
    let rows = rows_for(graph, scope, &period)?;
    if rows.is_empty() {
        return Err(refused(&format!(
            "The asset register holds no depreciation for {period}, so there is nothing to post. Record the month in the register first."
        )).into());
    }
    let mut accounts = None;
    let names = asset_names(graph, scope)?;
    let created_at = text(payload, "created_at");
    let mut posted = Vec::new();
    let mut already = Vec::new();
    let mut total = Money::zero();
    let history = CurrencyHistory::read(graph, scope)?;
    for row in &rows {
        // an asset worth its salvage value from the start, such as land, wears by nothing and must not stop the others
        if field(row, "journal_entry_id").is_empty()
            && journal_amount(row, "depreciation_amount")?.is_zero()
        {
            continue;
        }
        let outcome = (|| -> Result<PostingOutcome, StoreError> {
            if !field(row, "journal_entry_id").is_empty() {
                if graph.supports_atomic_posting_receipts() {
                    posted_row(
                        graph,
                        scope,
                        row,
                        &entry_date,
                        text(payload, "expense_account").trim(),
                        text(payload, "accumulated_account").trim(),
                    )?;
                }
                return Ok(PostingOutcome::AlreadyPosted(row.clone()));
            }
            if let Some(refusal) = periods::refusal_for(graph, scope, &entry_date)? {
                return Err(refused(&refusal));
            }
            if accounts.is_none() {
                accounts = Some(accounts_for(graph, scope, payload)?);
            }
            let accounts = accounts
                .as_ref()
                .ok_or_else(|| refused("Depreciation accounts are required."))?;
            post_row(graph, scope, row, accounts, &entry_date, &created_at)
        })();
        match outcome {
            Ok(PostingOutcome::Committed(stamped)) => {
                let stamped = turned(&history, DEPRECIATION_ENTRY, stamped)?;
                total = total.plus(&money(&stamped, "depreciation_amount")?);
                posted.push(with_asset_name(stamped, &names));
            }
            Ok(PostingOutcome::AlreadyPosted(current)) => {
                let current = turned(&history, DEPRECIATION_ENTRY, current)?;
                already.push(with_asset_name(current, &names));
            }
            Err(source) => {
                return Err(MonthPostingError {
                    source,
                    progress: Some(json!({
                        "period": period, "total": total.to_fixed(2), "posted": posted,
                        "already_posted": already, "stopped_at": field(row, "id"),
                    })),
                })
            }
        }
    }
    Ok(json!({
        "period": period,
        "total": total.to_fixed(2),
        "posted": posted,
        "already_posted": already,
    }))
}

/// Recover a single committed charge without executing a new posting.
pub fn committed_depreciation(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    request: &Value,
) -> Result<Option<Value>, StoreError> {
    let id = text(request, "depreciation_entry_id");
    if !graph.supports_atomic_posting_receipts() || id.trim().is_empty() {
        return Ok(None);
    }
    let row = match Records::new(graph, DEPRECIATION_ENTRY).get(scope, id.trim()) {
        Ok(row) => row,
        Err(StoreError::NotFound) => return Ok(None),
        Err(error) => return Err(error),
    };
    let entry_date = periods::last_day_of(field(&row, "period"))
        .ok_or_else(|| refused("That row's period does not read as a month."))?;
    posted_row(
        graph,
        scope,
        &row,
        &entry_date,
        text(request, "expense_account").trim(),
        text(request, "accumulated_account").trim(),
    )
}

/// Post the charge for one register row, named by its id.
pub fn post_one<G: Graph + ?Sized>(
    graph: &G,
    scope: &BookScope,
    payload: &Value,
) -> Result<Value, StoreError> {
    let row_id = text(payload, "depreciation_entry_id");
    if row_id.trim().is_empty() {
        return Err(refused(
            "Say which month's depreciation to post, by the row the register recorded.",
        ));
    }
    let row = Records::new(graph, DEPRECIATION_ENTRY).get(scope, row_id.trim())?;
    let period = field(&row, "period").to_string();
    let entry_date = periods::last_day_of(&period)
        .ok_or_else(|| refused("That row's period does not read as a month."))?;
    if !field(&row, "journal_entry_id").is_empty() {
        if graph.supports_atomic_posting_receipts() {
            if let Some(committed) = posted_row(
                graph,
                scope,
                &row,
                &entry_date,
                text(payload, "expense_account").trim(),
                text(payload, "accumulated_account").trim(),
            )? {
                return Ok(committed);
            }
        }
        return Err(refused(&format!(
            "The depreciation for {period} has already been posted to the ledger."
        )));
    }
    if let Some(refusal) = periods::refusal_for(graph, scope, &entry_date)? {
        return Err(refused(&refusal));
    }
    let accounts = accounts_for(graph, scope, payload)?;
    match post_row(
        graph,
        scope,
        &row,
        &accounts,
        &entry_date,
        &text(payload, "created_at"),
    )? {
        PostingOutcome::Committed(stamped) | PostingOutcome::AlreadyPosted(stamped) => Ok(stamped),
    }
}

/// The charges this Book has posted, newest month first, for one asset when asked.
pub fn list_posted<G: Graph + ?Sized>(
    graph: &G,
    scope: &BookScope,
    query: &Value,
) -> Result<Value, StoreError> {
    let asset = text(query, "asset_id");
    let period = text(query, "period");
    let mut rows: Vec<Value> = kept(graph, DEPRECIATION_ENTRY)
        .all_or_page(scope, 5000)?
        .into_iter()
        .filter(|row| !field(row, "journal_entry_id").trim().is_empty())
        .filter(|row| asset.trim().is_empty() || field(row, "asset_id") == asset.trim())
        .filter(|row| period.trim().is_empty() || field(row, "period") == period.trim())
        .collect();
    rows.sort_by(|a, b| {
        field(b, "period")
            .cmp(field(a, "period"))
            .then_with(|| field(a, "asset_id").cmp(field(b, "asset_id")))
    });
    let names = asset_names(graph, scope)?;
    Ok(Value::Array(
        rows.into_iter()
            .map(|row| with_asset_name(row, &names))
            .collect(),
    ))
}

/// What the Book still owes the register: the months recorded and not yet in the books.
///
/// A Book whose register has run ahead of its ledger is not wrong, it is late, and this says by how much rather than
/// leaving somebody to compare two lists by eye.
pub fn unposted<G: Graph + ?Sized>(graph: &G, scope: &BookScope) -> Result<Value, StoreError> {
    let rows = kept(graph, DEPRECIATION_ENTRY).every_newest_first(scope)?;
    let mut waiting: Vec<Value> = rows
        .into_iter()
        .filter(|row| field(row, "journal_entry_id").trim().is_empty())
        .collect();
    waiting.sort_by(|a, b| {
        field(a, "period")
            .cmp(field(b, "period"))
            .then_with(|| field(a, "asset_id").cmp(field(b, "asset_id")))
    });
    let mut total = Money::zero();
    for row in &waiting {
        total = total.plus(&money(row, "depreciation_amount")?);
    }
    let names = asset_names(graph, scope)?;
    Ok(json!({
        "unposted": waiting
            .into_iter()
            .map(|row| with_asset_name(row, &names))
            .collect::<Vec<Value>>(),
        "total": total.to_fixed(2),
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use vimbai_store::fake::MemoryGraph;
    use vimbai_store::write::remember;
    use vimbai_store::DEPRECIATION_ENTRY as REGISTER_ROWS;

    fn scope() -> BookScope {
        BookScope::new("user-1", "book-1")
    }

    fn business() -> (MemoryGraph, BookScope) {
        let graph = MemoryGraph::new();
        let scope = scope();
        crate::chart::seed_opening_chart(&graph, &scope, "business").expect("a chart");
        (graph, scope)
    }

    /// A month of wear the asset register has already worked out.
    fn register_row(
        graph: &MemoryGraph,
        scope: &BookScope,
        asset_id: &str,
        period: &str,
        amount: &str,
    ) -> Value {
        remember(
            graph,
            scope,
            REGISTER_ROWS,
            json!({"asset_id": asset_id, "period": period,
                    "depreciation_amount": amount, "method": "straight_line"}),
        )
        .expect("a register row")
    }

    fn lines_of(graph: &MemoryGraph, scope: &BookScope, entry_id: &str) -> Vec<Value> {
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

    /// The wear is a cost and the thing stays in the books at what it cost: the charge is an expense and the same amount
    /// sits in accumulated depreciation beside the asset rather than being taken off it.
    #[test]
    fn a_month_of_wear_is_a_cost_and_the_asset_keeps_its_price() {
        let (graph, scope) = business();
        let row = register_row(&graph, &scope, "asset-1", "2026-11", "250.00");
        let posted = post_month(&graph, &scope, &json!({"period": "2026-11"})).expect("posted");

        assert_eq!(field(&posted, "total"), "250.00");
        let charged = posted["posted"].as_array().expect("a list");
        assert_eq!(charged.len(), 1);
        let entry_id = field(&charged[0], "journal_entry_id").to_string();
        let lines = lines_of(&graph, &scope, &entry_id);
        // the accounts are found by what the chart calls them, not by a number somebody has to remember
        assert_eq!(
            money(&line(&lines, "6200"), "debit").expect("the charge"),
            Money::parse("250.00").expect("250")
        );
        assert_eq!(
            money(&line(&lines, "1510"), "credit").expect("the wear"),
            Money::parse("250.00").expect("250")
        );
        assert_eq!(field(&row, "period"), "2026-11");
    }

    /// The charge is dated at the end of the month it belongs to, because a month has no single day.
    #[test]
    fn the_charge_is_dated_at_the_end_of_its_month() {
        let (graph, scope) = business();
        register_row(&graph, &scope, "asset-1", "2026-02", "100.00");
        let posted = post_month(&graph, &scope, &json!({"period": "2026-02"})).expect("posted");
        let entry_id = field(&posted["posted"][0], "journal_entry_id").to_string();
        let entry = crate::ledger_book::get_entry(&graph, &scope, &entry_id).expect("the entry");
        assert_eq!(field(&entry, "entry_date"), "2026-02-28");
    }

    /// A second run of the same month posts nothing: the row carries the entry that posted it, so the wear cannot be
    /// charged twice by somebody pressing the button again.
    #[test]
    fn the_same_month_cannot_be_posted_twice() {
        let (graph, scope) = business();
        register_row(&graph, &scope, "asset-1", "2026-11", "250.00");
        post_month(&graph, &scope, &json!({"period": "2026-11"})).expect("posted");
        let again = post_month(&graph, &scope, &json!({"period": "2026-11"})).expect("run again");

        assert_eq!(field(&again, "total"), "0.00");
        assert!(again["posted"].as_array().expect("a list").is_empty());
        assert_eq!(again["already_posted"].as_array().expect("a list").len(), 1);
    }

    /// Several assets in one month are one entry each, so a reader can see which asset each charge belongs to.
    #[test]
    fn every_asset_in_a_month_gets_its_own_entry() {
        let (graph, scope) = business();
        register_row(&graph, &scope, "asset-1", "2026-11", "250.00");
        register_row(&graph, &scope, "asset-2", "2026-11", "80.00");
        register_row(&graph, &scope, "asset-3", "2026-10", "10.00");
        let posted = post_month(&graph, &scope, &json!({"period": "2026-11"})).expect("posted");

        assert_eq!(field(&posted, "total"), "330.00");
        assert_eq!(posted["posted"].as_array().expect("a list").len(), 2);
        let untouched = Records::new(&graph, REGISTER_ROWS)
            .list(&scope, 100)
            .expect("rows")
            .into_iter()
            .find(|row| field(row, "asset_id") == "asset-3")
            .expect("the October row");
        assert!(
            field(&untouched, "journal_entry_id").is_empty(),
            "another month's row is not posted by this one"
        );
    }

    #[test]
    fn a_month_the_register_never_worked_out_is_refused_rather_than_posted_empty() {
        let (graph, scope) = business();
        let refused = post_month(&graph, &scope, &json!({"period": "2026-11"}))
            .expect_err("nothing recorded");
        assert!(format!("{refused}").contains("nothing to post"));
    }

    #[test]
    fn a_period_that_does_not_read_as_a_month_is_refused() {
        let (graph, scope) = business();
        let refused =
            post_month(&graph, &scope, &json!({"period": "November"})).expect_err("not a month");
        assert!(format!("{refused}").contains("as a period such as"));
    }

    /// A closed month is not written into: the charge belongs in the month that is still open.
    #[test]
    fn a_closed_month_is_refused() {
        let (graph, scope) = business();
        register_row(&graph, &scope, "asset-1", "2026-11", "250.00");
        crate::periods::close_period(
            &graph,
            &scope,
            &json!({"period": "2026-11", "closes_on": "2026-11-30"}),
        )
        .expect("closed");
        let refused =
            post_month(&graph, &scope, &json!({"period": "2026-11"})).expect_err("closed month");
        assert!(
            format!("{refused}").contains("closed") || format!("{refused}").contains("2026-11")
        );
    }

    /// A household owns a car too. Its chart opens without depreciation, so the pair is opened once, and marked.
    #[test]
    fn a_book_without_the_accounts_has_them_opened_once() {
        let graph = MemoryGraph::new();
        let scope = scope();
        crate::chart::seed_opening_chart(&graph, &scope, "household").expect("a chart");
        // the Book already uses the number depreciation would have had
        crate::ledger_book::create_account(
            &graph,
            &scope,
            &json!({"account_number": "6200", "name": "Garden", "account_type": "expense"}),
        )
        .expect("an account");
        register_row(&graph, &scope, "asset-1", "2026-10", "250.00");
        register_row(&graph, &scope, "asset-1", "2026-11", "250.00");
        post_month(&graph, &scope, &json!({"period": "2026-10"})).expect("posted");
        post_month(&graph, &scope, &json!({"period": "2026-11"})).expect("posted");

        let opened: Vec<(String, String)> = crate::ledger_book::accounts(&graph, &scope)
            .expect("accounts")
            .iter()
            .filter(|row| row["provisional"] == json!(true))
            .map(|row| {
                (
                    field(row, "account_number").to_string(),
                    field(row, "role").to_string(),
                )
            })
            .collect();
        assert_eq!(
            opened,
            [
                ("1510".to_string(), "accumulated_depreciation".to_string()),
                ("6201".to_string(), "depreciation_expense".to_string()),
            ]
        );
    }

    /// An account the caller names is theirs to get right: a wrong one is refused, not quietly replaced.
    #[test]
    fn a_named_account_the_book_does_not_hold_is_refused() {
        let (graph, scope) = business();
        register_row(&graph, &scope, "asset-1", "2026-11", "250.00");
        let refused = post_month(
            &graph,
            &scope,
            &json!({"period": "2026-11", "expense_account": "6999"}),
        )
        .expect_err("no such account");
        assert!(format!("{refused}").contains("6999"));
    }

    /// Land wears by nothing. Its row is not a cost, and it does not stop the van's cost from being posted.
    #[test]
    fn a_charge_of_nothing_is_passed_over_and_the_rest_are_posted() {
        let (graph, scope) = business();
        register_row(&graph, &scope, "asset-1", "2026-11", "0.00");
        register_row(&graph, &scope, "asset-2", "2026-11", "250.00");
        let posted = post_month(&graph, &scope, &json!({"period": "2026-11"})).expect("posted");
        assert_eq!(field(&posted, "total"), "250.00");
        assert_eq!(posted["posted"].as_array().map(Vec::len), Some(1));
        let waiting = rows_for(&graph, &scope, "2026-11")
            .expect("rows")
            .iter()
            .filter(|row| is_waiting(row).expect("an amount"))
            .count();
        assert_eq!(waiting, 0);
    }

    /// One row can be posted on its own, and the register's own row keeps the entry that posted it.
    #[test]
    fn one_rows_charge_can_be_posted_by_its_id_and_is_then_marked() {
        let (graph, scope) = business();
        let row = register_row(&graph, &scope, "asset-9", "2026-11", "125.00");
        let row_id = field(&row, "id").to_string();
        let posted =
            post_one(&graph, &scope, &json!({"depreciation_entry_id": row_id})).expect("posted");
        assert!(!field(&posted, "journal_entry_id").is_empty());

        let again = post_one(&graph, &scope, &json!({"depreciation_entry_id": row_id}))
            .expect_err("already posted");
        assert!(format!("{again}").contains("already been posted"));
    }

    /// A charge is spoken about as the thing it belongs to, not by an id nobody recognises: the register owns the name and
    /// this only reads it.
    #[test]
    fn a_charge_is_named_after_the_thing_it_is_about() {
        let (graph, scope) = business();
        remember(
            &graph,
            &scope,
            FIXED_ASSET,
            json!({"asset_name": "Delivery van", "acquisition_cost": "12000.00"}),
        )
        .expect("an asset");
        let asset_id = Records::new(&graph, FIXED_ASSET)
            .list(&scope, 10)
            .expect("assets")[0]["id"]
            .as_str()
            .expect("an id")
            .to_string();
        register_row(&graph, &scope, &asset_id, "2026-11", "200.00");

        let waiting = unposted(&graph, &scope).expect("read");
        assert_eq!(field(&waiting["unposted"][0], "asset_name"), "Delivery van");

        let posted = post_month(&graph, &scope, &json!({"period": "2026-11"})).expect("posted");
        assert_eq!(field(&posted["posted"][0], "asset_name"), "Delivery van");
    }

    /// What the register has recorded and the books have not is stated as a figure, so a Book that is behind says by how
    /// much rather than leaving somebody to compare two lists by eye.
    #[test]
    fn what_is_recorded_and_not_yet_in_the_books_is_counted() {
        let (graph, scope) = business();
        register_row(&graph, &scope, "asset-1", "2026-10", "100.00");
        register_row(&graph, &scope, "asset-1", "2026-11", "100.00");
        post_month(&graph, &scope, &json!({"period": "2026-10"})).expect("posted");

        let waiting = unposted(&graph, &scope).expect("read");
        assert_eq!(field(&waiting, "total"), "100.00");
        assert_eq!(waiting["unposted"].as_array().expect("a list").len(), 1);

        let posted = list_posted(&graph, &scope, &json!({})).expect("listed");
        assert_eq!(posted.as_array().expect("a list").len(), 1);
    }
}
