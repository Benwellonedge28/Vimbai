//! Records that hold bare amounts, in a Book whose money may change.
//!
//! An asset, an appropriation or a petty cash fund holds amounts and no journal entry that says in which money they are. In a Book
//! that never changed its money there is nothing to say. Once it has, a new record is marked with the money it is written in, and
//! reading turns every amount into the present money. Nothing is rewritten by reading, and a record with no mark is from before the
//! first change. When a record is changed, the amounts it had before are kept under `earlier_figures`.

use serde_json::{json, Map, Value};
use vimbai_common::Money;
use vimbai_store::amounts::{wire, WIRE_AMOUNT_SCALE};
use vimbai_store::read::{field, money_or_nothing};
use vimbai_store::{
    created_record, BookScope, BookTextQuery, Graph, RecordKind, Records, StoreError, ACTIVITY,
    ACTIVITY_BUDGET, AMORTIZATION_ENTRY, APPROPRIATION, APPROPRIATION_TX, ASSET_DISPOSAL,
    ASSET_SCHEDULE, CUMULATIVE_REVALUATION, DEPRECIATION_ENTRY, DISPOSAL_ASSET, DISPOSAL_GROUP,
    FIXED_ASSET, IMPAIRMENT_TEST, INTANGIBLE_ASSET, LEASE_TERMINATION, PETTY_CASH_FUND,
    PETTY_CASH_REPLENISHMENT, PETTY_CASH_TRANSACTION, PETTY_CASH_VOUCHER, REVALUATION_ENTRY,
    REVALUATION_UTILIZATION, SCENARIO, TERMINATION_SETTLEMENT, ZERO_BASED_PACKAGE,
};

use super::revisions::CurrencyHistory;

/// The money a record's stored amounts are in. On a record that was turned: the money it was recorded in.
pub const RECORDED_IN: &str = "recorded_in";
const EARLIER: &str = "earlier_figures";

/// Which fields of a kind are amounts. A dot goes into a list or an object, a star into every value of one. Rates, percentages, days and counts are not amounts and
/// are never here.
pub const AMOUNTS: &[(RecordKind, &[&str])] = &[
    (
        FIXED_ASSET,
        &[
            "acquisition_cost",
            "purchase_cost",
            "salvage_value",
            "residual_value",
            "accumulated_depreciation",
            "net_book_value",
        ],
    ),
    (
        DEPRECIATION_ENTRY,
        &[
            "depreciation_amount",
            "accumulated_depreciation",
            "net_book_value",
        ],
    ),
    (
        ASSET_DISPOSAL,
        &[
            "disposal_value",
            "gain_loss",
            "disposal_proceeds",
            "original_cost",
            "accumulated_depreciation",
            "net_book_value",
            "profit_on_disposal",
            "loss_on_disposal",
            "journal_entry.entries.debit",
            "journal_entry.entries.credit",
        ],
    ),
    (
        ASSET_SCHEDULE,
        &[
            "total_cost",
            "total_accumulated_depreciation",
            "total_net_book_value",
            "category_summary.*.cost",
            "category_summary.*.accumulated",
            "category_summary.*.nbv",
        ],
    ),
    (
        INTANGIBLE_ASSET,
        &[
            "cost",
            "residual_value",
            "accumulated_amortization",
            "net_book_value",
        ],
    ),
    (
        AMORTIZATION_ENTRY,
        &[
            "amortization_amount",
            "accumulated_amortization",
            "net_book_value",
        ],
    ),
    (
        REVALUATION_ENTRY,
        &[
            "previous_value",
            "new_value",
            "revaluation_gain",
            "revaluation_loss",
            "depreciation_adjustment",
            "net_effect",
        ],
    ),
    (
        CUMULATIVE_REVALUATION,
        &[
            "total_revaluation_gain",
            "total_revaluation_loss",
            "total_utilized",
            "net_revaluation_reserve",
        ],
    ),
    (REVALUATION_UTILIZATION, &["amount"]),
    (
        DISPOSAL_GROUP,
        &[
            "total_carrying_amount",
            "total_fair_value",
            "impairment_loss",
        ],
    ),
    (DISPOSAL_ASSET, &["carrying_amount", "fair_value"]),
    (
        IMPAIRMENT_TEST,
        &[
            "carrying_amount",
            "fair_value_less_costs",
            "impairment_amount",
        ],
    ),
    (
        LEASE_TERMINATION,
        &[
            "remaining_payment_amount",
            "early_termination_penalty",
            "settlement_amount",
        ],
    ),
    (
        TERMINATION_SETTLEMENT,
        &[
            "remaining_lease_payments",
            "early_termination_penalty",
            "asset_return_value",
            "net_settlement",
        ],
    ),
    (
        APPROPRIATION,
        &[
            "approved_amount",
            "spent_amount",
            "committed_amount",
            "available_amount",
        ],
    ),
    (APPROPRIATION_TX, &["amount"]),
    // what one unit of the driver costs
    (ACTIVITY, &["driver_rate"]),
    (
        ACTIVITY_BUDGET,
        &["line_items.budgeted_cost", "total_budget"],
    ),
    (ZERO_BASED_PACKAGE, &["items.amount", "total_amount"]),
    (SCENARIO, &["net_projection"]),
    (
        PETTY_CASH_FUND,
        &[
            "maximum_balance",
            "minimum_balance",
            "replenishment_threshold",
            "replenishment_amount",
            "imprest_amount",
            "current_balance",
        ],
    ),
    (PETTY_CASH_TRANSACTION, &["amount"]),
    (PETTY_CASH_VOUCHER, &["amount"]),
    (
        PETTY_CASH_REPLENISHMENT,
        &["amount", "total_cash_disbursed"],
    ),
];

/// The store's own operations on one kind of record, with every amount in the Book's present money.
pub struct Kept<'a, G: Graph + ?Sized> {
    graph: &'a G,
    kind: RecordKind,
}

pub fn kept<G: Graph + ?Sized>(graph: &G, kind: RecordKind) -> Kept<'_, G> {
    Kept { graph, kind }
}

impl<G: Graph + ?Sized> Kept<'_, G> {
    fn records(&self) -> Records<'_, G> {
        Records::new(self.graph, self.kind)
    }

    pub fn create(&self, scope: &BookScope, fields: &Value) -> Result<Value, StoreError> {
        let history = CurrencyHistory::read(self.graph, scope)?;
        let mut fields = fields.clone();
        mark(&history, &mut fields);
        turned(&history, self.kind, self.records().create(scope, &fields)?)
    }

    /// Store a record and answer with it, with anything the store left out filled in from what was sent.
    pub fn remember(&self, scope: &BookScope, body: Value) -> Result<Value, StoreError> {
        let mut answer = created_record(&self.create(scope, &body)?);
        if let (Some(answer), Value::Object(fields)) = (answer.as_object_mut(), body) {
            for (key, value) in fields {
                answer.entry(key).or_insert(value);
            }
        }
        Ok(answer)
    }

    pub fn get(&self, scope: &BookScope, id: &str) -> Result<Value, StoreError> {
        let row = self.records().get(scope, id)?;
        turned(&CurrencyHistory::read(self.graph, scope)?, self.kind, row)
    }

    pub fn list(&self, scope: &BookScope, limit: usize) -> Result<Vec<Value>, StoreError> {
        self.all(scope, self.records().list(scope, limit)?)
    }

    pub fn every(&self, scope: &BookScope) -> Result<Vec<Value>, StoreError> {
        self.all(scope, self.records().every(scope)?)
    }

    pub fn every_newest_first(&self, scope: &BookScope) -> Result<Vec<Value>, StoreError> {
        self.all(scope, self.records().every_newest_first(scope)?)
    }

    pub fn all_or_page(&self, scope: &BookScope, page: usize) -> Result<Vec<Value>, StoreError> {
        self.all(scope, self.records().all_or_page(scope, page)?)
    }

    pub fn list_by_text(
        &self,
        scope: &BookScope,
        query: BookTextQuery<'_>,
    ) -> Result<Vec<Value>, StoreError> {
        self.all(scope, self.records().list_by_text(scope, query)?)
    }

    fn all(&self, scope: &BookScope, rows: Vec<Value>) -> Result<Vec<Value>, StoreError> {
        let history = CurrencyHistory::read(self.graph, scope)?;
        rows.into_iter()
            .map(|row| turned(&history, self.kind, row))
            .collect()
    }

    /// Change a record. Amounts in the patch are in the present money, so the record's other amounts are brought to it too.
    pub fn update(&self, scope: &BookScope, id: &str, patch: &Value) -> Result<Value, StoreError> {
        let history = CurrencyHistory::read(self.graph, scope)?;
        let patch = self.brought_along(&history, scope, id, patch)?;
        turned(
            &history,
            self.kind,
            self.records().update(scope, id, &patch)?,
        )
    }

    /// The same for a change that is written together with the record that says why. That one is new, so it is marked as new.
    pub fn archive_revision(
        &self,
        scope: &BookScope,
        id: &str,
        expected: &str,
        patch: &Value,
        archive_kind: RecordKind,
        archive: &Value,
    ) -> Result<Value, StoreError> {
        let history = CurrencyHistory::read(self.graph, scope)?;
        let patch = self.brought_along(&history, scope, id, patch)?;
        let mut archive = archive.clone();
        mark(&history, &mut archive);
        let row =
            self.records()
                .archive_revision(scope, id, expected, &patch, archive_kind, &archive)?;
        turned(&history, self.kind, row)
    }

    fn brought_along(
        &self,
        history: &CurrencyHistory,
        scope: &BookScope,
        id: &str,
        patch: &Value,
    ) -> Result<Value, StoreError> {
        let mut patch = patch.clone();
        let Some(fields) = patch.as_object_mut() else {
            return Ok(patch);
        };
        // what a caller read and hands back
        fields.remove(RECORDED_IN);
        fields.remove(EARLIER);
        let columns = amounts_of(self.kind)?;
        let states_an_amount = columns
            .iter()
            .any(|column| fields.contains_key(top(column)));
        let (Some(present), true) = (history.present(), states_an_amount) else {
            return Ok(patch);
        };
        let held = self.records().get(scope, id)?;
        let was_in = money_of(history, &held).unwrap_or(present);
        if was_in != present {
            let mut before = Map::new();
            before.insert(RECORDED_IN.into(), json!(was_in));
            for column in columns.iter().map(|column| top(column)) {
                if let Some(value) = held.get(column) {
                    before.insert(column.into(), value.clone());
                }
            }
            let mut earlier = held
                .get(EARLIER)
                .and_then(Value::as_array)
                .cloned()
                .unwrap_or_default();
            earlier.push(Value::Object(before));
            let now = turned(history, self.kind, held)?;
            for column in columns.iter().map(|column| top(column)) {
                if let Some(value) = now.get(column) {
                    fields
                        .entry(column.to_owned())
                        .or_insert_with(|| value.clone());
                }
            }
            fields.insert(EARLIER.into(), Value::Array(earlier));
        }
        fields.insert(RECORDED_IN.into(), json!(present));
        Ok(patch)
    }
}

/// Whether a Book holds any record of these kinds, so that a change of its money matters to it.
pub fn any_held(graph: &(impl Graph + ?Sized), scope: &BookScope) -> Result<bool, StoreError> {
    for (kind, _) in AMOUNTS {
        if !Records::new(graph, *kind).list(scope, 1)?.is_empty() {
            return Ok(true);
        }
    }
    Ok(false)
}

/// The money a stored record's amounts are in. `None` in a Book that never changed its money.
pub fn money_of<'a>(history: &'a CurrencyHistory, row: &'a Value) -> Option<&'a str> {
    let first = history.first()?;
    let marked = field(row, RECORDED_IN);
    Some(if marked.is_empty() { first } else { marked })
}

/// A stored record with its amounts in the present money, and `recorded_in` where they were in another.
pub fn turned(
    history: &CurrencyHistory,
    kind: RecordKind,
    mut row: Value,
) -> Result<Value, StoreError> {
    let Some(code) = money_of(history, &row).map(str::to_owned) else {
        return Ok(row);
    };
    if history.present() == Some(code.as_str()) {
        if let Some(fields) = row.as_object_mut() {
            fields.remove(RECORDED_IN);
        }
        return Ok(row);
    }
    let rate = history.rate_to_present(&code)?;
    for column in amounts_of(kind)? {
        turn(&mut row, column, &rate)?;
    }
    if row.is_object() {
        row[RECORDED_IN] = json!(code);
    }
    Ok(row)
}

fn top(column: &str) -> &str {
    column.split('.').next().unwrap_or(column)
}

fn amounts_of(kind: RecordKind) -> Result<&'static [&'static str], StoreError> {
    AMOUNTS
        .iter()
        .find(|(known, _)| *known == kind)
        .map(|(_, columns)| *columns)
        .ok_or_else(|| {
            StoreError::Invalid(format!(
                "Nobody said which fields of {} are amounts.",
                kind.label
            ))
        })
}

fn mark(history: &CurrencyHistory, fields: &mut Value) {
    if let (Some(present), true) = (history.present(), fields.is_object()) {
        fields[RECORDED_IN] = json!(present);
    }
}

/// Turn one amount at a rate. A dot goes into a list or an object, a star into every value of one. An amount that is not there stays not there.
///
/// Every digit is kept, so that adding what was turned gives what adding the originals gave, times the rate.
pub fn turn(row: &mut Value, column: &str, rate: &Money) -> Result<(), StoreError> {
    if let Value::Array(items) = row {
        return items
            .iter_mut()
            .try_for_each(|item| turn(item, column, rate));
    }
    if let Some((outer, inner)) = column.split_once('.') {
        if outer == "*" {
            return row
                .as_object_mut()
                .into_iter()
                .flat_map(|fields| fields.values_mut())
                .try_for_each(|within| turn(within, inner, rate));
        }
        return match row.get_mut(outer) {
            Some(within) => turn(within, inner, rate),
            None => Ok(()),
        };
    }
    if row.get(column).is_some_and(|held| !held.is_null()) {
        let amount = money_or_nothing(row, column)?.times(rate);
        row[column] = if amount.round(WIRE_AMOUNT_SCALE) == amount {
            wire(&amount)
        } else {
            json!(amount.to_every_place())
        };
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use vimbai_store::fake::MemoryGraph;
    use vimbai_store::BOOK_CURRENCY_CHANGE;

    fn scope() -> BookScope {
        BookScope::new("user-1", "book-1")
    }

    fn changes(graph: &MemoryGraph, position: usize, from: &str, to: &str, rate: &str) {
        Records::new(graph, BOOK_CURRENCY_CHANGE)
            .create(
                &scope(),
                &json!({"position": position, "from_currency": from, "to_currency": to,
                        "exchange_rate": rate}),
            )
            .expect("a change");
    }

    fn fund(graph: &MemoryGraph, most: &str) -> String {
        let made = kept(graph, PETTY_CASH_FUND)
            .create(
                &scope(),
                &json!({"fund_name": "Front desk", "maximum_balance": most, "minimum_balance": "20"}),
            )
            .expect("a fund");
        field(&made, "id").to_owned()
    }

    fn stored(graph: &MemoryGraph, id: &str) -> Value {
        Records::new(graph, PETTY_CASH_FUND)
            .get(&scope(), id)
            .expect("the record")
    }

    #[test]
    fn a_book_that_never_changed_its_money_keeps_its_records_as_they_are_sent() {
        let graph = MemoryGraph::new();
        let id = fund(&graph, "500");
        assert_eq!(stored(&graph, &id).get(RECORDED_IN), None);
        let read = kept(&graph, PETTY_CASH_FUND)
            .get(&scope(), &id)
            .expect("read");
        assert_eq!(read, stored(&graph, &id));
    }

    #[test]
    fn reading_turns_the_amounts_and_leaves_the_record_alone() {
        let graph = MemoryGraph::new();
        let id = fund(&graph, "500");
        changes(&graph, 0, "USD", "ZWG", "26.5");
        let later = fund(&graph, "900");
        changes(&graph, 1, "ZWG", "ZAR", "0.62");
        let funds = kept(&graph, PETTY_CASH_FUND);

        let read = funds.get(&scope(), &id).expect("read");
        assert_eq!(read["maximum_balance"], "8215.000000");
        assert_eq!(read[RECORDED_IN], "USD");
        assert_eq!(stored(&graph, &id)["maximum_balance"], "500");

        let all = funds.list(&scope(), 10).expect("both");
        let other = all.iter().find(|row| row["id"] == later.as_str());
        assert_eq!(other.expect("the other")["maximum_balance"], "558.000000");
        assert!(any_held(&graph, &scope()).expect("an answer"));
    }

    #[test]
    fn a_change_of_one_amount_brings_the_others_along_and_keeps_what_was_there() {
        let graph = MemoryGraph::new();
        let id = fund(&graph, "500");
        changes(&graph, 0, "USD", "ZWG", "26.5");
        let funds = kept(&graph, PETTY_CASH_FUND);

        funds
            .update(&scope(), &id, &json!({"fund_name": "Reception"}))
            .expect("a new name");
        assert_eq!(
            stored(&graph, &id)["minimum_balance"],
            "20",
            "no amount was changed"
        );

        let answer = funds
            .update(&scope(), &id, &json!({"maximum_balance": "9000"}))
            .expect("a new limit");
        assert_eq!(answer["maximum_balance"], "9000");
        assert_eq!(answer["minimum_balance"], "530.000000");
        let held = stored(&graph, &id);
        assert_eq!(held[RECORDED_IN], "ZWG");
        assert_eq!(held["minimum_balance"], "530.000000");
        assert_eq!(
            held[EARLIER],
            json!([{"recorded_in": "USD", "maximum_balance": "500", "minimum_balance": "20"}])
        );

        // the amounts that were read can be handed back
        let mut whole = funds.get(&scope(), &id).expect("read");
        for owner in ["user_id", "book_id"] {
            whole.as_object_mut().expect("a record").remove(owner);
        }
        funds.update(&scope(), &id, &whole).expect("the same again");
        assert_eq!(stored(&graph, &id), held);
    }

    #[test]
    fn amounts_inside_lists_and_objects_are_turned_and_nothing_is_rounded_away() {
        let rate = Money::parse("0.333333333").expect("a rate");
        let mut row = json!({
            "items": [{"amount": "10"}, {"amount": null}, {"name": "none"}],
            "by": {"vans": {"cost": "3", "count": 2}},
        });
        turn(&mut row, "items.amount", &rate).expect("turned");
        turn(&mut row, "by.*.cost", &rate).expect("turned");
        turn(&mut row, "missing.amount", &rate).expect("nothing to turn");
        assert_eq!(row["items"][0]["amount"], "3.33333333");
        assert_eq!(row["items"][1]["amount"], Value::Null);
        assert_eq!(
            row["by"]["vans"],
            json!({"cost": "0.999999999", "count": 2})
        );
    }

    #[test]
    fn a_kind_nobody_described_is_refused_once_the_money_has_changed() {
        let graph = MemoryGraph::new();
        Records::new(&graph, BOOK_CURRENCY_CHANGE)
            .create(
                &scope(),
                &json!({"from_currency": "USD", "to_currency": "ZWG",
                                      "exchange_rate": "2", "position": 0}),
            )
            .expect("a change");
        assert!(kept(&graph, vimbai_store::INVOICE)
            .every(&scope())
            .expect("none held")
            .is_empty());
        let made = kept(&graph, vimbai_store::INVOICE).update(&scope(), "i-1", &json!({"x": "1"}));
        assert!(made.is_err());
    }
}
