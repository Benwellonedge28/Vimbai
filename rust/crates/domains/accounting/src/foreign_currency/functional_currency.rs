//! The money a Book keeps, when it changes.
//!
//! A Book may change its money whenever its owner wants. No entry is rewritten: each keeps the amounts and the money it was recorded
//! in. The change is written down with its rate, new entries are in the new money, and a report turns the older ones into the new
//! money while it adds up. Every line of an entry is turned at the same rate, so an entry that balanced still balances.

use std::collections::{HashMap, HashSet};

use serde_json::{json, Value};
use vimbai_books::configuration::figures::{self, RECORDED_IN};
use vimbai_books::configuration::revisions::CurrencyHistory;
use vimbai_books::configuration::settings::{book_currency, places};
use vimbai_common::Money;
use vimbai_currency::registry::bundled;
use vimbai_store::amounts::{amount, wire};
use vimbai_store::read::{field, text};
use vimbai_store::{
    BookScope, Graph, Records, StoreError, BOOK_BUDGET, BOOK_CURRENCY_CHANGE, CASH_BANK_ACCOUNT,
    CASH_ENTRY, INVOICE, JOURNAL_ENTRY, JOURNAL_LINE, PAY_RUN, STANDARDS_CONFIG,
};

/// The journal entries as reports read them: every amount in the Book's present money, and `recorded_in` where that is not the money
/// the entry was recorded in. A Book that never changed its money gets back what it gave.
pub(crate) fn in_present_money(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    mut entries: Vec<Value>,
) -> Result<Vec<Value>, StoreError> {
    let history = CurrencyHistory::read(graph, scope)?;
    if history.is_empty() {
        return Ok(entries);
    }
    let kept_in = money_of_entries(&history, &entries);
    for (entry, code) in entries.iter_mut().zip(&kept_in) {
        let rate = history.rate_to_present(code)?;
        if history.present() == Some(code.as_str()) {
            continue;
        }
        for line in entry
            .get_mut("lines")
            .and_then(Value::as_array_mut)
            .into_iter()
            .flatten()
        {
            turn(line, &["debit", "credit"], &rate)?;
        }
        entry[RECORDED_IN] = json!(code);
    }
    Ok(entries)
}

/// The same entries as they were recorded, each saying in which money.
pub(crate) fn as_recorded(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    mut entries: Vec<Value>,
) -> Result<Vec<Value>, StoreError> {
    let history = CurrencyHistory::read(graph, scope)?;
    if !history.is_empty() {
        let kept_in = money_of_entries(&history, &entries);
        for (entry, code) in entries.iter_mut().zip(kept_in) {
            entry["currency"] = json!(code);
        }
    }
    Ok(entries)
}

/// Records that were posted with a journal entry, such as a sale or a bill, with the named amounts in the Book's present money.
pub(crate) fn posted_with_journals(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    mut rows: Vec<Value>,
    amounts: &[&str],
) -> Result<Vec<Value>, StoreError> {
    let history = CurrencyHistory::read(graph, scope)?;
    if history.is_empty() {
        return Ok(rows);
    }
    let entries = Records::new(graph, JOURNAL_ENTRY).every_with_children(scope, JOURNAL_LINE)?;
    let kept_in = money_of_entries(&history, &entries);
    let by_id: HashMap<&str, &str> = entries
        .iter()
        .zip(&kept_in)
        .map(|(entry, code)| (field(entry, "id"), code.as_str()))
        .collect();
    for row in &mut rows {
        let code = by_id
            .get(field(row, "journal_entry_id"))
            .copied()
            .unwrap_or_default();
        turn(row, amounts, &history.rate_to_present(code)?)?;
    }
    Ok(rows)
}

/// Records that say themselves which money the Book kept when they were written, under `marked`.
pub(crate) fn marked(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    mut rows: Vec<Value>,
    columns: &[(&str, &str)],
) -> Result<Vec<Value>, StoreError> {
    let history = CurrencyHistory::read(graph, scope)?;
    let Some(present) = history.present() else {
        return Ok(rows);
    };
    for row in &mut rows {
        for (column, mark) in columns {
            let rate = history.rate_to_present(field(row, mark))?;
            turn(row, &[*column], &rate)?;
            row[*mark] = json!(present);
        }
    }
    Ok(rows)
}

fn turn(row: &mut Value, columns: &[&str], rate: &Money) -> Result<(), StoreError> {
    if *rate == Money::from_i64(1) {
        return Ok(());
    }
    columns
        .iter()
        .try_for_each(|column| figures::turn(row, column, rate))
}

/// The money an entry is in when that is one the Book used to keep, or `None` for the present one.
///
/// Something begun before a change is finished in the money it was begun in: a month of insurance paid in dollars is used up in
/// dollars, and the asset account comes to nothing.
pub(crate) fn former_money(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    code: &str,
) -> Result<Option<String>, StoreError> {
    if code.is_empty() {
        return Ok(None);
    }
    let history = CurrencyHistory::read(graph, scope)?;
    if history.present().is_none_or(|present| present == code) {
        return Ok(None);
    }
    history.rate_to_present(code)?;
    Ok(Some(code.to_owned()))
}

/// The money one journal entry was recorded in, when that is one the Book used to keep.
pub(crate) fn former_money_of_entry(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    entry_id: &str,
) -> Result<Option<String>, StoreError> {
    let history = CurrencyHistory::read(graph, scope)?;
    let Some(present) = history.present() else {
        return Ok(None);
    };
    let entries = Records::new(graph, JOURNAL_ENTRY).every_with_children(scope, JOURNAL_LINE)?;
    let kept_in = money_of_entries(&history, &entries);
    let code = entries
        .iter()
        .zip(kept_in)
        .find(|(entry, _)| field(entry, "id") == entry_id)
        .map_or_else(
            || history.first().unwrap_or_default().to_owned(),
            |(_, code)| code,
        );
    Ok((code != present).then_some(code))
}

/// The money each entry was recorded in, in the order given.
///
/// A change remembers the last stamps of the journal. An entry they lead back to was there before the change. An entry without a
/// stamp is older than stamps are. An entry that takes another back is in the money of the one it takes back, whenever it was made,
/// so the two always come to nothing. An entry that finishes something begun before the change says so itself.
fn money_of_entries(history: &CurrencyHistory, entries: &[Value]) -> Vec<String> {
    let before: HashMap<&str, &str> = entries
        .iter()
        .map(|entry| (field(entry, "entry_hash"), field(entry, "prev_hash")))
        .collect();
    let covered: Vec<HashSet<&str>> = history
        .changes()
        .iter()
        .map(|change| {
            let mut seen: HashSet<&str> = HashSet::new();
            for head in &change.journal_heads {
                let mut at = head.as_str();
                while let Some((stamp, previous)) = before.get_key_value(at) {
                    if !seen.insert(stamp) {
                        break;
                    }
                    at = previous;
                }
            }
            seen
        })
        .collect();
    let by_id: HashMap<&str, &Value> = entries
        .iter()
        .map(|entry| (field(entry, "id"), entry))
        .collect();
    entries
        .iter()
        .map(|entry| {
            let mut origin = entry;
            let mut steps = 0;
            while let Some(taken_back) = by_id.get(field(origin, "reverses_entry_id")) {
                steps += 1;
                if steps > entries.len() {
                    break;
                }
                origin = taken_back;
            }
            let said = field(origin, RECORDED_IN);
            if !said.is_empty() {
                return said.to_owned();
            }
            let stamp = field(origin, "entry_hash");
            let change = history
                .changes()
                .iter()
                .zip(&covered)
                .find(|(_, seen)| stamp.is_empty() || seen.contains(stamp));
            match change {
                Some((change, _)) => change.from.clone(),
                None => history.present().unwrap_or_default().to_owned(),
            }
        })
        .collect()
}

/// `GET /accounting/book-currency`: the money the Book keeps, and every change of it.
pub fn book_money(graph: &(impl Graph + ?Sized), scope: &BookScope) -> Result<Value, StoreError> {
    let currency = book_currency(graph, scope)?;
    let changes: Vec<Value> = CurrencyHistory::read(graph, scope)?
        .changes()
        .iter()
        .map(|change| {
            json!({
                "from_currency": change.from,
                "to_currency": change.to,
                "exchange_rate": change.rate.to_every_place(),
                "changed_at": change.changed_at,
                "reason": change.reason,
            })
        })
        .collect();
    Ok(json!({ "currency": currency, "changes": changes }))
}

/// `POST /accounting/book-currency`: keep the Book in another money from now on.
///
/// `exchange_rate` is what one unit of the old money is worth in the new. When the new money is the bigger one it can be said the
/// other way round, as `old_units_for_one`. Neither is needed where a law fixed the rate, nor in a Book that holds nothing yet.
pub fn change_book_money(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    payload: &Value,
) -> Result<Value, StoreError> {
    let to = text(payload, "currency").trim().to_uppercase();
    if to.is_empty() {
        return Err(StoreError::BadRequest(
            "Say which currency this Book will keep.".into(),
        ));
    }
    record_change(graph, scope, &to, payload)?;
    let settings = Records::new(graph, STANDARDS_CONFIG);
    let held = settings
        .every_newest_first(scope)?
        .into_iter()
        .find(|row| !field(row, "reporting_currency").trim().is_empty());
    match held {
        Some(row) => settings.update(
            scope,
            field(&row, "id"),
            &json!({ "reporting_currency": to }),
        )?,
        None => settings.create(
            scope,
            &json!({"organization_id": scope.book_id, "primary_standard": "ifrs",
                    "selected_standards": [], "reporting_currency": to}),
        )?,
    };
    book_money(graph, scope)
}

/// Write the change down. The caller then saves the setting itself.
pub(crate) fn record_change(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    to: &str,
    payload: &Value,
) -> Result<(), StoreError> {
    places(graph, scope, to)?;
    let from = book_currency(graph, scope)?;
    if from == to {
        return Ok(());
    }
    let history = CurrencyHistory::read(graph, scope)?;
    if history.present().is_some_and(|present| present == to) {
        // written down by an earlier request that stopped before it saved the setting
        return Ok(());
    }
    let entries = Records::new(graph, JOURNAL_ENTRY).every_with_children(scope, JOURNAL_LINE)?;
    if entries.is_empty() && history.is_empty() && !holds_other_figures(graph, scope)? {
        return Ok(());
    }
    let rate = rate_of(&from, to, payload)?;
    let followed: HashSet<&str> = entries
        .iter()
        .map(|entry| field(entry, "prev_hash"))
        .collect();
    let heads: Vec<&str> = entries
        .iter()
        .map(|entry| field(entry, "entry_hash"))
        .filter(|stamp| !stamp.is_empty() && !followed.contains(stamp))
        .collect();
    Records::new(graph, BOOK_CURRENCY_CHANGE).create(
        scope,
        &json!({
            "position": history.changes().len(),
            "from_currency": from,
            "to_currency": to,
            "exchange_rate": rate.to_every_place(),
            "changed_at": text(payload, "changed_at"),
            "reason": text(payload, "reason"),
            "journal_heads": heads,
        }),
    )?;
    Ok(())
}

fn holds_other_figures(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
) -> Result<bool, StoreError> {
    for kind in [CASH_BANK_ACCOUNT, CASH_ENTRY, INVOICE, PAY_RUN, BOOK_BUDGET] {
        if !Records::new(graph, kind).list(scope, 1)?.is_empty() {
            return Ok(true);
        }
    }
    figures::any_held(graph, scope)
}

fn rate_of(from: &str, to: &str, payload: &Value) -> Result<Money, StoreError> {
    let stated = |key: &str| -> Result<Option<Money>, StoreError> {
        if text(payload, key).trim().is_empty() && !payload.get(key).is_some_and(Value::is_number) {
            return Ok(None);
        }
        let figure = amount(payload, key)?;
        if figure.is_zero() || figure.is_negative() {
            return Err(StoreError::BadRequest(format!(
                "{key} has to be more than nothing."
            )));
        }
        Ok(Some(figure))
    };
    let one = Money::from_i64(1);
    if let Some(rate) = stated("exchange_rate")? {
        return Ok(rate);
    }
    if let Some(units) = stated("old_units_for_one")? {
        return Ok(one.over(&units));
    }
    let register = bundled();
    let legal = register
        .money(from)
        .ok()
        .and_then(|old| register.successor(old.currency()))
        .filter(|change| {
            register
                .money(to)
                .is_ok_and(|new| new.currency() == change.to())
        });
    match legal {
        Some(change) => Ok(one.over(change.ratio().old_units())),
        None => Err(StoreError::BadRequest(format!(
            "This Book already has figures in {from}. They will not be changed, but its reports need to know what one \
             {from} is worth in {to}: give exchange_rate, or old_units_for_one for how many {from} make one {to}."
        ))),
    }
}

/// A cash account's running balance after `moved`, an amount in the money the Book kept as `moved_in`, with the money it is in.
pub(crate) fn balance_after(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    account: &Value,
    moved: &Money,
    moved_in: &str,
) -> Result<Value, StoreError> {
    let balance = vimbai_store::amounts::stored_amount(account, "current_balance")?;
    let history = CurrencyHistory::read(graph, scope)?;
    let Some(present) = history.present() else {
        return Ok(json!({ "current_balance": wire(&balance.plus(moved)) }));
    };
    let balance = balance.times(&history.rate_to_present(field(account, "balance_currency"))?);
    let moved = moved.times(&history.rate_to_present(moved_in)?);
    Ok(json!({
        "current_balance": wire(&balance.plus(&moved)),
        "balance_currency": present,
    }))
}
