#![forbid(unsafe_code)]
//! sales-ledger-control-service: debtor transactions, the balance each debtor runs, and the control account.
//!
//! The ledger is the transactions and nothing else. A debtor's balance is replayed from them in creation
//! order - an invoice and a refund add, a credit note, payment and bad debt each take away - so the balance is
//! never a stored figure that can drift from the entries behind it.
//!
//! Behaviours kept as shipped, each pinned by a test:
//!
//! * a transaction type that neither adds nor takes away is accepted and moves nothing;
//! * the control account is the five movement totals, and its closing figure is invoices and refunds less credit
//!   notes, payments and bad debts - which is the same number the per-debtor replay reaches, so reconciling the two
//!   is a comparison rather than a calculation;
//! * the reconciliation counts anything under a cent as reconciled;
//! * an as-at date keeps the transactions up to that day, read as calendar days rather than by clock time;
//! * a debtor balance reports the last ten transactions of that debtor, not the last ten in the book.

use std::collections::BTreeSet;

use serde_json::{json, Value};

use vimbai_common::dates::day_of;
use vimbai_common::ledger::{entry_amount, replayed_balances, UnreadableAmount};
use vimbai_common::Money;
use vimbai_store::amounts::{amount_on, amount_or_zero, wire};
use vimbai_store::read::{field, text};
use vimbai_store::write::remember;
use vimbai_store::{BookScope, Graph, Records, StoreError, DEBTOR_TRANSACTION};

const INVOICE: &str = "invoice";
/// Money paid back to a customer undoes a payment, so it adds. Until 2026-12-26 it took away.
const REFUND: &str = "refund";
const TAKING_AWAY: [&str; 3] = ["credit_note", "payment", "bad_debt"];
const LAST_SHOWN: usize = 10;

/// What each balance-adding or balance-taking transaction does, in one place.
fn movement(kind: &str) -> i8 {
    if kind == INVOICE || kind == REFUND {
        1
    } else if TAKING_AWAY.contains(&kind) {
        -1
    } else {
        0
    }
}

/// The whole ledger, in the order it was written.
fn transactions(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
) -> Result<Vec<Value>, StoreError> {
    Records::new(graph, DEBTOR_TRANSACTION).every(scope)
}

/// Each debtor's balance, replayed from the ledger by the one shared walk.
fn replayed(rows: &[Value]) -> Result<Vec<(String, Money)>, StoreError> {
    replayed_balances(rows, "debtor_id", movement).map_err(unreadable)
}

fn unreadable(entry: UnreadableAmount) -> StoreError {
    StoreError::Invalid(entry.to_string())
}

/// The amount of one transaction, or an error that names it.
fn moved_by(row: &Value) -> Result<Money, StoreError> {
    entry_amount(row).map_err(unreadable)
}

fn balance_of(balances: &[(String, Money)], debtor_id: &str) -> Money {
    balances
        .iter()
        .find(|(debtor, _)| debtor == debtor_id)
        .map(|(_, balance)| balance.clone())
        .unwrap_or_else(Money::zero)
}

/// `POST /transactions`.
pub fn add_debtor_transaction(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    payload: &Value,
) -> Result<Value, StoreError> {
    let debtor = text(payload, "debtor_id");
    if debtor.is_empty() {
        return Err(vimbai_store::read::refused("debtor_id is required"));
    }
    let direction = movement(&text(payload, "transaction_type"));
    // a transaction that moves what is owed has to say by how much
    let moved = if direction == 0 {
        amount_or_zero(payload, "amount")?
    } else {
        vimbai_store::read::money(payload, "amount")?
    };
    let mut before = transactions(graph, scope)?;
    before.retain(|row| field(row, "debtor_id") == debtor);
    let running = balance_of(&replayed(&before)?, &debtor);
    let after = match direction {
        0 => running,
        up if up > 0 => running.plus(&moved),
        _ => running.minus(&moved),
    };

    let mut body = payload.clone();
    if let Some(fields) = body.as_object_mut() {
        fields.remove("id");
        fields.entry("date").or_insert(json!(""));
        // the balance is the ledger's to stamp, never the caller's
        fields.insert("balance".into(), wire(&after));
    } else {
        return Err(vimbai_store::read::refused(
            "a transaction must be an object",
        ));
    }
    remember(graph, scope, DEBTOR_TRANSACTION, body)
}

/// `GET /control-account/summary`.
pub fn control_summary(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    query: &Value,
) -> Result<Value, StoreError> {
    control_of(&transactions(graph, scope)?, query)
}

fn control_of(rows: &[Value], query: &Value) -> Result<Value, StoreError> {
    let as_at = query
        .get("as_of_date")
        .and_then(Value::as_str)
        .map(str::to_owned);
    let cutoff = as_at.as_deref().and_then(day_of);

    let mut invoices = Money::zero();
    let mut credit_notes = Money::zero();
    let mut payments = Money::zero();
    let mut refunds = Money::zero();
    let mut bad_debts = Money::zero();
    let mut counted = 0usize;
    let mut debtors: BTreeSet<&str> = BTreeSet::new();

    for row in rows {
        if let Some(cutoff) = cutoff {
            match day_of(field(row, "date")) {
                Some(day) if day <= cutoff => {}
                _ => continue,
            }
        }
        let moved = moved_by(row)?;
        match field(row, "transaction_type") {
            INVOICE => invoices = invoices.plus(&moved),
            "credit_note" => credit_notes = credit_notes.plus(&moved),
            "payment" => payments = payments.plus(&moved),
            REFUND => refunds = refunds.plus(&moved),
            "bad_debt" => bad_debts = bad_debts.plus(&moved),
            _ => {}
        }
        counted += 1;
        let debtor = field(row, "debtor_id");
        if !debtor.is_empty() {
            debtors.insert(debtor);
        }
    }

    let closing = invoices
        .plus(&refunds)
        .minus(&credit_notes)
        .minus(&payments)
        .minus(&bad_debts);

    Ok(json!({
        "as_of_date": as_at.unwrap_or_default(),
        "total_invoices": wire(&invoices),
        "total_credit_notes": wire(&credit_notes),
        "total_payments": wire(&payments),
        "total_refunds": wire(&refunds),
        "total_bad_debts": wire(&bad_debts),
        "closing_balance": wire(&closing),
        "transaction_count": counted,
        "debtor_count": debtors.len(),
    }))
}

/// `GET /debtors/{debtor_id}/balance`.
pub fn debtor_balance(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    debtor_id: &str,
) -> Result<Value, StoreError> {
    let mut held = transactions(graph, scope)?;
    held.retain(|row| field(row, "debtor_id") == debtor_id);
    let mut balance = Money::zero();
    for row in &mut held {
        let kind = field(row, "transaction_type");
        match movement(kind) {
            1 => balance = balance.plus(&moved_by(row)?),
            -1 => balance = balance.minus(&moved_by(row)?),
            _ => {}
        }
        // the stamp was right when it was written; what is shown has to agree with the balance now
        row["balance"] = wire(&balance);
    }
    let recent = &held[held.len().saturating_sub(LAST_SHOWN)..];

    Ok(json!({
        "debtor_id": debtor_id,
        "balance": wire(&balance),
        "transaction_count": held.len(),
        "transactions": recent,
    }))
}

/// `GET /debtors`.
pub fn list_debtors(graph: &(impl Graph + ?Sized), scope: &BookScope) -> Result<Value, StoreError> {
    let balances = replayed(&transactions(graph, scope)?)?;
    let total = Money::sum(balances.iter().map(|(_, balance)| balance));
    Ok(json!({
        "debtors": balances
            .iter()
            .map(|(debtor, balance)| json!({"debtor_id": debtor, "balance": wire(balance)}))
            .collect::<Vec<_>>(),
        "total_balance": wire(&total),
    }))
}

/// `POST /reconcile`: the control account against the sum of the debtor balances.
pub fn reconcile(graph: &(impl Graph + ?Sized), scope: &BookScope) -> Result<Value, StoreError> {
    let rows = transactions(graph, scope)?;
    let ledger = Money::sum(replayed(&rows)?.iter().map(|(_, balance)| balance));
    let control = control_of(&rows, &json!({}))?;
    let control = amount_on(&control, "closing_balance")?;
    let difference = control.minus(&ledger).abs();
    let one_cent = Money::from_i64(1).over(&Money::from_i64(100));
    let reconciled = difference.lt(&one_cent);

    Ok(json!({
        "control_account_balance": wire(&control),
        "sales_ledger_total": wire(&ledger),
        "difference": wire(&difference),
        "reconciled": reconciled,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use vimbai_store::fake::FakeGraph;
    use vimbai_store::sqlite::SqliteGraph;

    fn scope() -> BookScope {
        BookScope::new("user-1", "book-1")
    }

    fn ledger() -> Vec<Value> {
        vec![
            json!({"id": "t-1", "debtor_id": "d-1", "transaction_type": "invoice", "amount": "1000.000000", "date": "2026-01-01"}),
            json!({"id": "t-2", "debtor_id": "d-1", "transaction_type": "payment", "amount": "400.000000", "date": "2026-01-10"}),
            json!({"id": "t-3", "debtor_id": "d-2", "transaction_type": "invoice", "amount": "250.500000", "date": "2026-01-20"}),
            json!({"id": "t-4", "debtor_id": "d-1", "transaction_type": "credit_note", "amount": "100.000000", "date": "2026-02-01"}),
        ]
    }

    /// The store answers with the newest first.
    fn stored(mut rows: Vec<Value>) -> FakeGraph {
        rows.reverse();
        FakeGraph::returning(rows)
    }

    /// Two thousand and some invoices of 1.00, written into a real store.
    fn long_ledger() -> SqliteGraph {
        let graph = SqliteGraph::in_memory().expect("a store");
        for number in 0..2_005 {
            let row = json!({"debtor_id": "d-1", "transaction_type": "invoice", "amount": "1.00",
                             "date": "2026-01-01", "number": number});
            remember(&graph, &scope(), DEBTOR_TRANSACTION, row).expect("kept");
        }
        graph
    }

    #[test]
    fn a_long_ledger_is_added_up_to_the_last_transaction() {
        let graph = long_ledger();
        let total = json!("2005.000000");
        let account = debtor_balance(&graph, &scope(), "d-1").expect("balanced");
        assert_eq!(account["balance"], total);
        assert_eq!(account["transaction_count"], json!(2_005));
        // the last ten are the newest ten, in the order they were written
        let shown = account["transactions"].as_array().expect("a list");
        let shown: Vec<_> = shown.iter().map(|row| row["number"].clone()).collect();
        assert_eq!(shown, (1_995..2_005).map(|n| json!(n)).collect::<Vec<_>>());

        // a request that follows a cursor still gets the whole balance
        let paged = scope().after("zzz");
        let debtors = list_debtors(&graph, &paged).expect("listed");
        assert_eq!(debtors["total_balance"], total);
        let answer = reconcile(&graph, &paged).expect("reconciled");
        assert_eq!(answer["control_account_balance"], total);
        assert_eq!(answer["sales_ledger_total"], total);
    }

    #[test]
    fn an_unreadable_amount_gives_an_error_that_names_the_transaction() {
        let mut rows = ledger();
        rows[2]["amount"] = json!("25O.50");
        let graph = stored(rows);
        for answer in [
            debtor_balance(&graph, &scope(), "d-2"),
            list_debtors(&graph, &scope()),
            control_summary(&graph, &scope(), &json!({})),
            reconcile(&graph, &scope()),
        ] {
            let StoreError::Invalid(reason) = answer.expect_err("no balance") else {
                panic!("a refusal");
            };
            assert!(reason.contains("t-3"), "{reason}");
        }
        // another customer's balance is known
        let other = debtor_balance(&graph, &scope(), "d-1").expect("balanced");
        assert_eq!(other["balance"], json!("500.000000"));
    }

    #[test]
    fn a_debtors_balance_is_the_replay_of_its_own_transactions() {
        let graph = stored(ledger());
        let answer = debtor_balance(&graph, &scope(), "d-1").expect("balanced");
        assert_eq!(answer["balance"], json!("500.000000"));
        assert_eq!(answer["transaction_count"], json!(3));
    }

    #[test]
    fn the_control_account_is_the_movements_and_its_closing_figure_agrees_with_the_replay() {
        let graph = stored(ledger());
        let answer = control_summary(&graph, &scope(), &json!({})).expect("summarised");
        assert_eq!(answer["total_invoices"], json!("1250.500000"));
        assert_eq!(answer["total_payments"], json!("400.000000"));
        assert_eq!(answer["closing_balance"], json!("750.500000"));
        assert_eq!(answer["debtor_count"], json!(2));
    }

    #[test]
    fn an_as_at_date_keeps_only_the_transactions_up_to_that_day() {
        let graph = stored(ledger());
        let answer = control_summary(&graph, &scope(), &json!({"as_of_date": "2026-01-20"}))
            .expect("summarised");
        assert_eq!(answer["transaction_count"], json!(3));
        assert_eq!(answer["closing_balance"], json!("850.500000"));
    }

    #[test]
    fn reconciling_compares_the_two_and_counts_a_cent_as_agreed() {
        let graph = stored(ledger());
        let answer = reconcile(&graph, &scope()).expect("reconciled");
        assert_eq!(answer["difference"], json!("0.000000"));
        assert_eq!(answer["reconciled"], json!(true));
    }

    #[test]
    fn a_refund_undoes_a_payment_and_the_control_account_knows_of_it() {
        let row = |id: &str, kind: &str, amount: &str, stamp: &str| {
            json!({"id": id, "debtor_id": "d-1", "transaction_type": kind, "amount": amount,
                   "balance": stamp, "date": "2026-01-01"})
        };
        // the last two were stamped when a refund still took away
        let rows = vec![
            row("t-1", "invoice", "100.00", "100.000000"),
            row("t-2", "payment", "120.00", "-20.000000"),
            row("t-3", "refund", "20.00", "-40.000000"),
            row("t-4", "memo", "5.00", "-40.000000"),
        ];
        let graph = stored(rows.clone());
        let account = debtor_balance(&graph, &scope(), "d-1").expect("balanced");
        assert_eq!(account["balance"], json!("0.000000"));
        let shown = account["transactions"].as_array().expect("a list");
        let shown: Vec<_> = shown.iter().map(|row| row["balance"].clone()).collect();
        assert_eq!(shown, ["100.000000", "-20.000000", "0.000000", "0.000000"]);

        let control = control_summary(&graph, &scope(), &json!({})).expect("summarised");
        assert_eq!(control["total_refunds"], json!("20.000000"));
        assert_eq!(control["closing_balance"], json!("0.000000"));
        let answer = reconcile(&graph, &scope()).expect("reconciled");
        assert_eq!(answer["difference"], json!("0.000000"));
        assert_eq!(answer["reconciled"], json!(true));

        // a new one is stamped the same way
        let store = SqliteGraph::in_memory().expect("a store");
        let kept: Vec<_> = rows
            .iter()
            .map(|row| add_debtor_transaction(&store, &scope(), row).expect("kept"))
            .collect();
        assert_eq!(kept[2]["balance"], json!("0.000000"));
    }

    #[test]
    fn a_type_that_neither_adds_nor_takes_away_moves_nothing() {
        let graph = FakeGraph::returning(vec![json!({
            "id": "t-1", "debtor_id": "d-1", "transaction_type": "memo", "amount": "500.000000",
            "date": "2026-01-01"
        })]);
        let answer = list_debtors(&graph, &scope()).expect("listed");
        assert_eq!(answer["total_balance"], json!("0.000000"));
        assert_eq!(answer["debtors"].as_array().unwrap().len(), 0);
    }

    #[test]
    fn a_transaction_is_stamped_with_the_balance_it_leaves_behind() {
        let graph = FakeGraph::queue(vec![
            ledger().into_iter().rev().collect(),
            vec![json!({"id": "t-5", "balance": "700.500000"})],
        ]);
        let answer = add_debtor_transaction(
            &graph,
            &scope(),
            &json!({"debtor_id": "d-1", "transaction_type": "payment", "amount": 300, "date": "2026-03-01"}),
        )
        .expect("kept");
        assert_eq!(answer["balance"], json!("700.500000"));
    }

    #[test]
    fn a_transaction_that_moves_money_says_how_much_and_one_that_does_not_changes_nothing() {
        let store = vimbai_store::fake::MemoryGraph::new();
        let add = |kind: &str, amount: Value| {
            let row = json!({"debtor_id": "p-1", "transaction_type": kind, "amount": amount, "date": "2026-03-01"});
            add_debtor_transaction(&store, &scope(), &row)
        };
        assert!(add("payment", Value::Null).is_err());
        assert!(add("payment", json!("some")).is_err());
        assert_eq!(
            add("payment", json!("40.00")).expect("kept")["balance"],
            json!("-40.000000")
        );
        // until 2026-12-27 a memo of 500 was stamped as if it had been an invoice
        assert_eq!(
            add("memo", json!("500.00")).expect("kept")["balance"],
            json!("-40.000000")
        );
    }
}
