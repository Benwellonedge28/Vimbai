#![forbid(unsafe_code)]
//! P21's proof: one Book is opened, trades, closes a month and is reported on, end to end, and every report agrees with the
//! ledger.
//!
//! A person signs up and opens a Book the way the app does. In January the owner puts money in, stock is bought on credit,
//! goods are sold on credit and for cash, a customer pays, rent and a supplier are paid. January is closed; a late January
//! entry is refused and February goes on. Then the trial balance, the profit and loss, the balance sheet, the cash flow and
//! the general ledger are read, each compared with the figures the entries make and with each other.
use std::collections::BTreeMap;
use std::sync::Arc;

use axum::body::Body;
use axum::http::{Method, Request, StatusCode};
use common::Money;
use serde_json::{json, Value};
use store::fake::MemoryGraph;
use tower::ServiceExt;

struct Book {
    router: axum::Router,
    user: String,
    book: String,
    /// Account name to number, from the Book's own chart.
    accounts: BTreeMap<String, String>,
}

impl Book {
    async fn call(&self, method: Method, path: &str, body: Value) -> (StatusCode, Value) {
        let mut request = Request::builder()
            .method(method)
            .uri(path)
            .header("content-type", "application/json");
        if !self.user.is_empty() {
            request = request.header("x-user-id", &self.user);
        }
        if !self.book.is_empty() {
            request = request.header("x-book-id", &self.book);
        }
        let response = self
            .router
            .clone()
            .oneshot(request.body(Body::from(body.to_string())).unwrap())
            .await
            .unwrap();
        let status = response.status();
        let bytes = axum::body::to_bytes(response.into_body(), 8_000_000)
            .await
            .unwrap();
        (
            status,
            serde_json::from_slice(&bytes).unwrap_or(Value::Null),
        )
    }

    async fn opened() -> Self {
        let mut book = Book {
            router: vimbai_api::routed(Some(Arc::new(MemoryGraph::new()))),
            user: String::new(),
            book: String::new(),
            accounts: BTreeMap::new(),
        };
        let (status, person) = book
            .call(
                Method::POST,
                "/identity/users/register",
                json!({"email": "stall@example.com", "password": "Str0ng-pass-9", "first_name": "Rudo"}),
            )
            .await;
        assert!(status.is_success(), "{person}");
        book.user = person["id"].as_str().unwrap().to_owned();
        let (status, opened) = book
            .call(
                Method::POST,
                "/books",
                json!({"name": "Rudo's Hardware", "currency": "USD", "tier": "business"}),
            )
            .await;
        assert!(status.is_success(), "{opened}");
        book.book = opened["book"]["id"].as_str().unwrap().to_owned();
        let (status, chart) = book
            .call(Method::GET, "/accounting/accounts", Value::Null)
            .await;
        assert_eq!(status, StatusCode::OK, "{chart}");
        let rows = chart
            .as_array()
            .cloned()
            .or_else(|| chart["accounts"].as_array().cloned())
            .unwrap();
        for row in rows {
            book.accounts.insert(
                row["name"].as_str().unwrap_or_default().to_owned(),
                row["account_number"]
                    .as_str()
                    .unwrap_or_default()
                    .to_owned(),
            );
        }
        book
    }

    fn number(&self, name: &str) -> &str {
        self.accounts
            .get(name)
            .unwrap_or_else(|| panic!("the chart keeps {name}"))
    }

    /// Post one entry: (account name, debit, credit) lines on a day.
    async fn post(
        &self,
        day: &str,
        what: &str,
        lines: &[(&str, &str, &str)],
    ) -> (StatusCode, Value) {
        let lines: Vec<Value> = lines
            .iter()
            .map(|(name, debit, credit)| {
                json!({"account_number": self.number(name), "debit": debit, "credit": credit})
            })
            .collect();
        self.call(
            Method::POST,
            "/accounting/journal-entries",
            json!({"entry_date": day, "description": what, "status": "posted", "lines": lines}),
        )
        .await
    }

    async fn read(&self, path: &str) -> Value {
        let (status, body) = self.call(Method::GET, path, Value::Null).await;
        assert_eq!(status, StatusCode::OK, "{path}: {body}");
        body
    }
}

/// One trade: its day, what it was, and its lines as (account name, debit, credit).
type Trade<'a> = (&'a str, &'a str, &'a [(&'a str, &'a str, &'a str)]);

fn amount(value: &Value) -> Money {
    Money::parse(
        value
            .as_str()
            .unwrap_or_else(|| panic!("an amount: {value}")),
    )
    .expect("an amount")
}

fn sum_of<'a>(rows: impl Iterator<Item = &'a Value>) -> Money {
    Money::sum(
        rows.map(|row| amount(&row["amount"]))
            .collect::<Vec<_>>()
            .iter(),
    )
}

#[tokio::test]
async fn a_book_trades_for_a_month_closes_it_and_every_report_agrees_with_the_ledger() {
    let book = Book::opened().await;

    // January
    let trades: [Trade; 8] = [
        (
            "2026-01-02",
            "the owner puts money in",
            &[("Bank", "10000", "0"), ("Owner's Equity", "0", "10000")],
        ),
        (
            "2026-01-05",
            "stock bought on credit",
            &[
                ("Inventory", "3000", "0"),
                ("Accounts Payable", "0", "3000"),
            ],
        ),
        (
            "2026-01-09",
            "goods sold on credit",
            &[("Accounts Receivable", "5000", "0"), ("Sales", "0", "5000")],
        ),
        (
            "2026-01-09",
            "the cost of those goods",
            &[("Cost of Sales", "2000", "0"), ("Inventory", "0", "2000")],
        ),
        (
            "2026-01-15",
            "a cash sale",
            &[("Cash", "250.75", "0"), ("Sales", "0", "250.75")],
        ),
        (
            "2026-01-20",
            "the customer pays part",
            &[("Bank", "3000", "0"), ("Accounts Receivable", "0", "3000")],
        ),
        (
            "2026-01-25",
            "January's rent",
            &[("Rent", "800", "0"), ("Bank", "0", "800")],
        ),
        (
            "2026-01-28",
            "the supplier is paid part",
            &[("Accounts Payable", "1500", "0"), ("Bank", "0", "1500")],
        ),
    ];
    for (day, what, lines) in trades {
        let (status, body) = book.post(day, what, lines).await;
        assert!(status.is_success(), "{what}: {body}");
    }

    // January closes, and nothing more goes into it
    let (status, closed) = book
        .call(
            Method::POST,
            "/accounting/closed-periods",
            json!({"period": "2026-01", "closes_on": "2026-01-31", "closed_by": book.user, "note": "month end"}),
        )
        .await;
    assert!(status.is_success(), "{closed}");
    let (status, late) = book
        .post(
            "2026-01-30",
            "a late January bill",
            &[("Office Expenses", "40", "0"), ("Cash", "0", "40")],
        )
        .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{late}");
    let months = book.read("/accounting/closed-periods").await;
    assert!(
        months["closed_months"]
            .as_array()
            .unwrap()
            .contains(&json!("2026-01")),
        "{months}"
    );
    let (status, february) = book
        .post(
            "2026-02-03",
            "a February cash sale",
            &[("Cash", "400", "0"), ("Sales", "0", "400")],
        )
        .await;
    assert!(status.is_success(), "{february}");

    // what the entries make, worked out here from the trades themselves
    let money = |text: &str| Money::parse(text).unwrap();
    let revenue = money("5250.75");
    let expenses = money("2800");
    let profit = money("2450.75");
    let bank = money("10700");
    let cash = money("250.75");
    let receivable = money("2000");
    let inventory = money("1000");
    let payable = money("1500");
    let owner = money("10000");

    // the trial balance at the end of January balances, and each account's balance is the ledger's
    let trial = book
        .read("/accounting/trial-balance?as_of_date=2026-01-31")
        .await;
    let rows = trial["accounts"].as_array().unwrap();
    let debits = Money::sum(
        rows.iter()
            .map(|row| amount(&row["debit"]))
            .collect::<Vec<_>>()
            .iter(),
    );
    let credits = Money::sum(
        rows.iter()
            .map(|row| amount(&row["credit"]))
            .collect::<Vec<_>>()
            .iter(),
    );
    assert_eq!(debits, credits, "the trial balance balances: {trial}");
    let side = |name: &str, key: &str| {
        let number = book.number(name);
        amount(
            &rows
                .iter()
                .find(|row| row["account_number"] == json!(number))
                .unwrap()[key],
        )
    };
    assert_eq!(side("Bank", "debit"), bank);
    assert_eq!(
        side("Cash", "debit"),
        cash,
        "February's sale is after the report date"
    );
    assert_eq!(side("Accounts Receivable", "debit"), receivable);
    assert_eq!(side("Inventory", "debit"), inventory);
    assert_eq!(side("Accounts Payable", "credit"), payable);
    assert_eq!(side("Owner's Equity", "credit"), owner);

    // the profit and loss for January is the trading, and nothing else
    let income = book
        .read("/accounting/income-statement?start_date=2026-01-01&end_date=2026-01-31")
        .await;
    assert_eq!(amount(&income["total_revenue"]), revenue, "{income}");
    assert_eq!(amount(&income["total_expense"]), expenses, "{income}");
    assert_eq!(amount(&income["net_income"]), profit, "{income}");
    assert_eq!(
        sum_of(income["revenues"].as_array().unwrap().iter()),
        revenue
    );
    assert_eq!(
        sum_of(income["expenses"].as_array().unwrap().iter()),
        expenses
    );

    // the balance sheet balances, and carries January's profit
    let sheet = book
        .read("/accounting/balance-sheet?as_of_date=2026-01-31")
        .await;
    let assets = bank.plus(&cash).plus(&receivable).plus(&inventory);
    assert_eq!(amount(&sheet["total_assets"]), assets, "{sheet}");
    assert_eq!(amount(&sheet["total_liabilities"]), payable, "{sheet}");
    assert_eq!(
        amount(&sheet["total_equity"]),
        owner.plus(&profit),
        "{sheet}"
    );
    assert_eq!(
        amount(&sheet["total_liabilities_equity"]),
        amount(&sheet["total_assets"])
    );
    assert_eq!(sum_of(sheet["assets"].as_array().unwrap().iter()), assets);

    // the cash flow moves exactly the money the cash and bank accounts moved, with nothing unclassified
    let flow = book
        .read("/accounting/cash-flow?start_date=2026-01-01&end_date=2026-01-31")
        .await;
    assert_eq!(amount(&flow["opening_cash"]), Money::zero(), "{flow}");
    assert_eq!(amount(&flow["closing_cash"]), bank.plus(&cash), "{flow}");
    assert_eq!(
        amount(&flow["classified"]),
        amount(&flow["net_change"]),
        "{flow}"
    );
    assert_eq!(flow["unclassified"], json!(0), "{flow}");
    let net = |title: &str| {
        amount(
            &flow["sections"]
                .as_array()
                .unwrap()
                .iter()
                .find(|section| section["title"] == json!(title))
                .unwrap()["net"],
        )
    };
    // trading brought in 3,250.75 and paid out 2,300; the owner's 10,000 is financing
    assert_eq!(net("Operating"), money("950.75"), "{flow}");
    assert_eq!(net("Financing"), owner, "{flow}");

    // the general ledger's closing balances are the trial balance's
    let ledger = book
        .read("/accounting/general-ledger?start_date=2026-01-01&end_date=2026-01-31")
        .await;
    for account in ledger["accounts"].as_array().unwrap() {
        let number = account["account_number"].as_str().unwrap();
        let row = rows
            .iter()
            .find(|row| row["account_number"] == json!(number))
            .unwrap();
        let on_trial = amount(&row["debit"]).minus(&amount(&row["credit"]));
        let kept = amount(&account["end_balance"]);
        let signed = if account["normal_balance"] == json!("credit") {
            kept.negate()
        } else {
            kept
        };
        assert_eq!(
            signed, on_trial,
            "{number} in the general ledger and the trial balance"
        );
    }

    // and the ledger's own checks find nothing wrong with the Book
    let checks = book.read("/accounting/ledger/checks").await;
    assert_eq!(checks["failed"], json!(0), "{checks:#}");
}
