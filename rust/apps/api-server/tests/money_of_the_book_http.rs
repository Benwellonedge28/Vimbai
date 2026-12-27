#![forbid(unsafe_code)]
//! A Book in money without cents and a Book in money with three decimal places, over HTTP: raise an invoice, post it, be paid.

use std::sync::Arc;

use axum::body::Body;
use axum::http::{Method, Request, StatusCode};
use serde_json::{json, Value};
use store::fake::MemoryGraph;
use tower::ServiceExt;

struct Book {
    router: axum::Router,
    id: String,
}

impl Book {
    async fn call(&self, method: Method, path: &str, body: Value) -> (StatusCode, Value) {
        let mut request = Request::builder()
            .method(method)
            .uri(path)
            .header("content-type", "application/json")
            .header("x-user-id", "user-1");
        if !self.id.is_empty() {
            request = request.header("x-book-id", &self.id);
        }
        let request = request.body(Body::from(body.to_string())).unwrap();
        let response = self.router.clone().oneshot(request).await.unwrap();
        let status = response.status();
        let bytes = axum::body::to_bytes(response.into_body(), 4_000_000)
            .await
            .unwrap();
        (
            status,
            serde_json::from_slice(&bytes).unwrap_or(Value::Null),
        )
    }

    async fn post(&self, path: &str, body: Value) -> Value {
        let (status, answer) = self.call(Method::POST, path, body).await;
        assert!(status.is_success(), "{path}: {status} {answer}");
        answer
    }

    async fn open(currency: &str) -> Self {
        let mut book = Self {
            router: vimbai_api::records::router(Arc::new(MemoryGraph::new())),
            id: String::new(),
        };
        let opened = book
            .post(
                "/books",
                json!({"name": "The Shop", "tier": "business", "currency": currency}),
            )
            .await;
        book.id = opened["book"]["id"].as_str().expect("an id").to_string();
        book.post(
            "/customers",
            json!({"customer_id": "ACME-1", "customer_name": "Acme"}),
        )
        .await;
        book
    }

    fn invoice(total: &str) -> Value {
        json!({"invoice_number": "INV-1", "customer_id": "ACME-1", "invoice_date": "2026-12-01",
               "due_date": "2026-12-31", "total_amount": total,
               "items": [{"description": "Rice", "quantity": 1, "amount": total}]})
    }

    /// The invoice, its entry in the sales journal and its payment, all for the same exact figure.
    async fn sells(&self, total: &str, shown: &str) {
        let raised = self.post("/invoices", Self::invoice(total)).await;
        assert_eq!(raised["amount_due"], json!(shown));

        self.post(
            "/accounting/sales-journal",
            json!({"invoice_number": "INV-1", "customer_id": "ACME-1", "entry_date": "2026-12-01",
                   "total_amount": total, "tax_amount": "0"}),
        )
        .await;
        let report = "/accounting/income-statement?start_date=2026-12-01&end_date=2026-12-31";
        let (status, statement) = self.call(Method::GET, report, json!({})).await;
        assert_eq!(status, StatusCode::OK, "{statement}");
        assert_eq!(statement["net_income"], json!(shown), "{statement}");

        let paid = self
            .post(
                "/invoices/INV-1/record-payment",
                json!({"payment_amount": total}),
            )
            .await;
        assert_eq!(paid["outstanding"], json!("0.000000"), "{paid}");
    }
}

#[tokio::test]
async fn a_book_in_yen_sells_in_whole_yen() {
    let book = Book::open("JPY").await;
    let (status, why) = book
        .call(Method::POST, "/invoices", Book::invoice("15735.50"))
        .await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{why}");
    assert!(
        why.to_string().contains("JPY has no decimal places"),
        "{why}"
    );
    book.sells("15735", "15735.000000").await;
}

#[tokio::test]
async fn a_book_in_dinars_sells_to_the_third_decimal_place() {
    let book = Book::open("kwd").await;
    book.sells("1234567890123.456", "1234567890123.456000")
        .await;
}

#[tokio::test]
async fn a_book_is_not_opened_in_money_nobody_knows() {
    let router = vimbai_api::records::router(Arc::new(MemoryGraph::new()));
    let nobody = Book {
        router,
        id: String::new(),
    };
    let asked = json!({"name": "The Shop", "tier": "business", "currency": "QQQ"});
    let (status, why) = nobody.call(Method::POST, "/books", asked).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{why}");
    let (_, books) = nobody.call(Method::GET, "/books", json!({})).await;
    assert!(!books.to_string().contains("The Shop"), "{books}");
}

#[tokio::test]
async fn the_catalogue_says_which_money_has_ended() {
    let book = Book::open("USD").await;
    let (status, list) = book
        .call(Method::GET, "/currencies/catalogue", json!({}))
        .await;
    assert_eq!(status, StatusCode::OK, "{list}");
    let rows = list["currencies"].as_array().expect("rows");
    assert_eq!(list["count"], json!(rows.len()));
    let of = |code: &str| rows.iter().find(|row| row["code"] == code).expect("a row");
    assert_eq!(of("BGN")["replaced_by"], json!("EUR"));
    assert_eq!(of("BGN")["in_use"], json!(false));
    assert_eq!(of("XCG")["in_use"], json!(true));
}

impl Book {
    async fn get(&self, path: &str) -> Value {
        let (status, answer) = self.call(Method::GET, path, json!({})).await;
        assert!(status.is_success(), "{path}: {status} {answer}");
        answer
    }

    async fn with_a_chart() -> Self {
        let book = Self::open("USD").await;
        for (number, name, kind, side) in [
            ("1000", "Cash", "asset", "debit"),
            ("3100", "Retained earnings", "equity", "credit"),
            ("4000", "Sales", "revenue", "credit"),
            ("5000", "Rent", "expense", "debit"),
        ] {
            let account = json!({"account_number": number, "name": name, "account_type": kind,
                                 "normal_balance": side});
            book.call(Method::POST, "/accounting/accounts", account)
                .await;
        }
        book
    }

    async fn enters(&self, day: &str, debit: &str, credit: &str, amount: &str) -> String {
        let entry = json!({"entry_date": day, "description": "Traded", "status": "posted", "lines": [
            {"account_number": debit, "debit": amount, "credit": "0"},
            {"account_number": credit, "debit": "0", "credit": amount}]});
        let posted = self.post("/accounting/journal-entries", entry).await;
        posted["id"].as_str().expect("an id").to_owned()
    }

    async fn balance(&self, number: &str, side: &str) -> Value {
        let trial = self.get("/accounting/trial-balance").await;
        assert_eq!(trial["is_balanced"], json!(true), "{trial}");
        let rows = trial["accounts"].as_array().expect("rows");
        rows.iter()
            .find(|row| row["account_number"] == number)
            .map_or(Value::Null, |row| row[side].clone())
    }

    async fn changes_money(&self, asked: Value) -> Value {
        self.post("/accounting/book-currency", asked).await
    }

    async fn journal(&self) -> Vec<Value> {
        let listed = self.get("/accounting/journal-entries").await;
        let mut rows = listed
            .as_array()
            .or_else(|| listed["entries"].as_array())
            .expect("entries")
            .clone();
        for row in &mut rows {
            // which money it is in is said beside it, once there is more than one
            row.as_object_mut().expect("an entry").remove("currency");
        }
        rows
    }
}

#[tokio::test]
async fn a_book_changes_its_money_and_its_entries_stay_as_they_were() {
    let book = Book::with_a_chart().await;
    let first = book.enters("2026-03-01", "1000", "4000", "100.10").await;
    let before = book.journal().await;

    let (status, why) = book
        .call(
            Method::POST,
            "/accounting/book-currency",
            json!({"currency": "ZWG"}),
        )
        .await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{why}");
    assert_eq!(book.balance("1000", "debit").await, json!("100.100000"));

    let now = book
        .changes_money(json!({"currency": "zwg", "exchange_rate": "26.5"}))
        .await;
    assert_eq!(now["currency"], json!("ZWG"));
    assert_eq!(now["changes"][0]["from_currency"], json!("USD"));
    assert_eq!(book.journal().await, before, "no entry is rewritten");
    assert_eq!(book.balance("1000", "debit").await, json!("2652.650000"));

    // a new entry is in the new money, and taking the old one back leaves exactly the new one
    book.enters("2026-03-02", "1000", "4000", "7.35").await;
    assert_eq!(book.balance("1000", "debit").await, json!("2660.000000"));
    let postings = book.get("/accounting/accounts/1000/postings").await;
    assert_eq!(postings["total_debit"], json!("2660.000000"), "{postings}");
    book.post(
        &format!("/accounting/journal-entries/{first}/reverse"),
        json!({}),
    )
    .await;
    assert_eq!(book.balance("1000", "debit").await, json!("7.350000"));

    // changed once more, said the other way round
    book.changes_money(json!({"currency": "ZAR", "old_units_for_one": "2"}))
        .await;
    assert_eq!(book.balance("1000", "debit").await, json!("3.675000"));
    let chain = book.get("/accounting/ledger/integrity").await;
    assert!(!chain.to_string().contains("\"verified\":false"), "{chain}");
    assert!(!chain.to_string().contains("\"valid\":false"), "{chain}");
    let listed = book.get("/accounting/journal-entries").await.to_string();
    assert!(listed.contains("USD") && listed.contains("ZWG"), "{listed}");
}

#[tokio::test]
async fn the_settings_route_does_not_read_old_figures_as_new_money() {
    let book = Book::with_a_chart().await;
    book.enters("2026-03-01", "1000", "4000", "100").await;
    let path = format!(
        "/accounting-standards/organizations/{}/configuration",
        book.id
    );
    let asked = json!({"primary_standard": "ifrs", "reporting_currency": "ZWG"});
    let (status, why) = book.call(Method::POST, &path, asked).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{why}");
    let asked = json!({"primary_standard": "ifrs", "reporting_currency": "ZWG",
                       "exchange_rate": "26.5"});
    book.post(&path, asked).await;
    assert_eq!(book.balance("1000", "debit").await, json!("2650.000000"));
    let money = book.get("/accounting/book-currency").await;
    assert_ne!(money["changes"][0]["changed_at"], json!(""), "{money}");
}

#[tokio::test]
async fn a_year_that_saw_a_change_of_money_closes() {
    let book = Book::with_a_chart().await;
    book.enters("2025-03-01", "1000", "4000", "100.01").await;
    book.enters("2025-03-02", "5000", "1000", "33.33").await;
    // one third, which no decimal ends
    book.changes_money(json!({"currency": "ZAR", "old_units_for_one": "3"}))
        .await;
    book.enters("2025-12-01", "1000", "4000", "10").await;
    for month in 1..=12 {
        let period = json!({"period": format!("2025-{month:02}"), "year": 2025, "month": month,
                            "closes_on": "2026-01-05"});
        book.post("/accounting/closed-periods", period).await;
    }
    book.post("/accounting/year-end-close", json!({"year": "2025"}))
        .await;
    assert_ne!(
        book.balance("3100", "credit").await,
        json!("0.000000"),
        "the profit moved"
    );
    let sales = book.balance("4000", "credit").await;
    assert!(
        sales.is_null() || sales == json!("0.000000"),
        "sales start the new year at nothing: {sales}"
    );
}

#[tokio::test]
async fn cash_and_invoices_follow_the_books_money() {
    let book = Book::with_a_chart().await;
    let account = json!({"account_code": "TILL", "account_name": "Till", "account_type": "cash",
                         "opening_balance": "100"});
    book.post("/cashbook/accounts", account).await;
    book.post("/invoices", Book::invoice("80")).await;
    book.changes_money(json!({"currency": "ZWG", "exchange_rate": "25"}))
        .await;
    let received = json!({"book_type": "receipts", "entry_date": "2026-12-02", "amount": "10",
                          "is_debit": true, "bank_account": "TILL", "status": "posted"});
    book.post("/cashbook/entries", received).await;
    let accounts = book.get("/cashbook/accounts").await;
    assert_eq!(accounts[0]["current_balance"], json!("2510.000000"));
    assert_eq!(accounts[0]["opening_balance"], json!("2500.000000"));
    assert_eq!(accounts[0]["balance_currency"], json!("ZWG"));
    let summary = book.get("/cashbook/summary/TILL").await;
    assert_eq!(summary["closing_balance"], json!("2510.000000"));
    // the customer still owes what the invoice says, in the money it was raised in
    let invoice = book.get("/invoices/INV-1").await;
    assert_eq!(invoice["amount_due"], json!("80.000000"), "{invoice}");
    assert_eq!(invoice["total_currency"], json!("USD"), "{invoice}");
}

#[tokio::test]
async fn the_rate_a_law_fixed_need_not_be_typed() {
    let book = Book::open("BGN").await;
    let account = json!({"account_code": "TILL", "account_name": "Till", "account_type": "cash",
                         "opening_balance": "1955.83"});
    book.post("/cashbook/accounts", account).await;
    book.changes_money(json!({"currency": "EUR"})).await;
    let accounts = book.get("/cashbook/accounts").await;
    assert_eq!(accounts[0]["current_balance"], json!("1000.000000"));
}
