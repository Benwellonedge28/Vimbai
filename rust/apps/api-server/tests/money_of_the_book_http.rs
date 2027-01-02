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
        let router = vimbai_api::records::router(Arc::new(MemoryGraph::new()));
        Self::open_on(router, currency).await
    }

    async fn open_on(router: axum::Router, currency: &str) -> Self {
        let mut book = Self {
            router,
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

#[tokio::test]
async fn the_catalogue_says_where_money_is_used_and_who_issues_it() {
    let book = Book::open("USD").await;
    let list = book.get("/currencies/catalogue").await;
    let rows = list["currencies"].as_array().expect("rows");
    let of = |code: &str| rows.iter().find(|row| row["code"] == code).expect("a row");
    let places = |code: &str| -> Vec<&str> {
        let used = of(code)["used_in"].as_array().expect("places");
        used.iter()
            .filter_map(|place| place["name"].as_str())
            .collect()
    };
    assert_eq!(places("ZWG"), ["Zimbabwe"]);
    assert_eq!(places("ZAR"), ["Lesotho", "Namibia", "South Africa"]);
    assert!(places("USD").contains(&"Zimbabwe") && places("EUR").contains(&"Bulgaria"));
    assert!(places("ZWL").is_empty(), "it is no longer used");
    assert_eq!(of("ZWG")["issued_by"], json!(["Reserve Bank of Zimbabwe"]));
    // nobody on record is an empty list, not a guess
    assert_eq!(of("TOP")["issued_by"], json!([]));
}

#[tokio::test]
async fn the_catalogue_says_what_cash_there_is_and_where_old_money_goes() {
    let book = Book::open("USD").await;
    let list = book.get("/currencies/catalogue").await;
    let rows = list["currencies"].as_array().expect("rows");
    let of = |code: &str| rows.iter().find(|row| row["code"] == code).expect("a row");
    let pieces = of("USD")["notes_and_coins"].as_array().expect("pieces");
    assert_eq!(
        pieces.first(),
        Some(&json!({"face": "100.00", "kind": "banknote"}))
    );
    assert_eq!(
        pieces.last(),
        Some(&json!({"face": "0.01", "kind": "coin"}))
    );
    // the dollar is a note and a coin
    let ones = pieces.iter().filter(|piece| piece["face"] == "1.00");
    assert_eq!(ones.count(), 2);
    assert_eq!(of("TOP")["notes_and_coins"], json!([]));
    assert_eq!(
        of("BGN")["exchanged_at"],
        json!([{"at": "the Bulgarian National Bank", "until": null}])
    );
    assert_eq!(
        of("CAD")["cash_rounding"],
        json!([{"place": "CA", "step": "0.05"}])
    );
    assert_eq!(of("ZWG")["cash_rounding"], json!([]));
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

/// A Book in dollars, on the test store and on a store that writes a journal and its receipt together.
async fn dollar_books() -> [Book; 2] {
    let kept = store::sqlite::SqliteGraph::in_memory().expect("a store");
    [
        Book::open("USD").await,
        Book::open_on(vimbai_api::records::router(Arc::new(kept)), "USD").await,
    ]
}

fn to_zwg() -> Value {
    json!({"currency": "ZWG", "exchange_rate": "26.5"})
}

#[tokio::test]
async fn an_asset_goes_on_in_the_new_money_and_an_old_month_is_posted_in_the_old() {
    for book in dollar_books().await {
        let van = json!({"asset_code": "V-1", "asset_name": "Van", "category": "vehicles",
                         "acquisition_date": "2026-01-01", "acquisition_cost": "1200", "salvage_value": "0",
                         "useful_life_years": 1, "depreciation_method": "straight_line"});
        let van = book
            .post("/records/fixed-assets-register/assets", van)
            .await;
        let at = format!(
            "/records/fixed-assets-register/assets/{}",
            van["id"].as_str().expect("an id")
        );
        book.post(
            &format!("{at}/depreciate?period=2026-01"),
            json!({"period": "2026-01"}),
        )
        .await;
        book.changes_money(to_zwg()).await;

        let seen = book.get(&at).await;
        assert_eq!(seen["acquisition_cost"], json!("31800.000000"), "{seen}");
        assert_eq!(seen["net_book_value"], json!("29150.000000"), "{seen}");
        let sum = book.get("/records/fixed-assets-register/summary").await;
        assert_eq!(sum["total_net_book_value"], json!("29150.00"), "{sum}");

        // the next month is charged in the new money, and the register still adds up
        let next = book
            .post(
                &format!("{at}/depreciate?period=2026-02"),
                json!({"period": "2026-02"}),
            )
            .await;
        assert_eq!(next["depreciation_amount"], json!("2650.000000"), "{next}");
        let seen = book.get(&at).await;
        assert_eq!(seen["acquisition_cost"], json!("31800.000000"), "{seen}");
        assert_eq!(seen["net_book_value"], json!("26500.000000"), "{seen}");
        assert_eq!(
            seen["earlier_figures"][0]["net_book_value"],
            json!("1100.000000")
        );

        // January was worked out in dollars and reaches the books as the same 100 dollars
        for month in ["2026-01", "2026-02"] {
            let posted = book
                .post("/accounting/depreciation", json!({"period": month}))
                .await;
            assert_eq!(posted["total"], json!("2650.00"), "{posted}");
        }
        let entries = book.journal().await;
        let january = entries
            .iter()
            .find(|entry| entry.to_string().contains("Depreciation for 2026-01"))
            .expect("January");
        assert_eq!(january["recorded_in"], json!("USD"), "{january}");
        assert!(january.to_string().contains("\"100.000000\""), "{january}");
        let statement = "/accounting/income-statement?start_date=2026-01-01&end_date=2026-02-28";
        assert_eq!(
            book.get(statement).await["net_income"],
            json!("-5300.000000")
        );
        let chain = book.get("/accounting/ledger/integrity").await;
        assert!(!chain.to_string().contains("\"valid\":false"), "{chain}");
    }
}

#[tokio::test]
async fn a_prepaid_month_is_used_up_in_the_money_that_was_paid() {
    for book in dollar_books().await {
        let bank = json!({"account_name": "Bank", "account_number": "1010", "account_code": "bank", "account_type": "bank", "opening_balance": "500.00",
                          "currency": "USD"});
        book.post("/cashbook/accounts", bank).await;
        let paid = json!({"reference_number": "INS-1", "total_amount": "100.00", "months": "3",
                          "covers_from": "2026-01", "entry_date": "2026-01-05", "expense_account": "6100",
                          "paid_from": "bank", "money_account": "1010"});
        let paid = book.post("/accounting/prepayments", paid).await;
        book.changes_money(json!({"currency": "ZWG", "exchange_rate": "26.4587"}))
            .await;
        for month in ["2026-01", "2026-02", "2026-03"] {
            book.post(
                "/accounting/prepayments/release",
                json!({"prepayment_id": paid["id"], "period": month}),
            )
            .await;
        }
        let prepaid = paid["prepaid_account"].as_str().expect("an account");
        let left = book.balance(prepaid, "debit").await;
        assert!(left.is_null() || left == json!("0.000000"), "{left}");
        let listed = book.get("/accounting/prepayments").await;
        assert_eq!(listed[0]["total_amount"], json!("2645.870000"), "{listed}");
        let cost = book.balance("6100", "debit").await;
        assert_eq!(cost, json!("2645.870000"));
    }
}

#[tokio::test]
async fn petty_cash_and_appropriations_carry_on_in_the_new_money() {
    for book in dollar_books().await {
        let fund = json!({"fund_code": "F-1", "fund_name": "Front desk", "maximum_balance": "100",
                          "minimum_balance": "10", "replenishment_threshold": "20"});
        let fund = book.post("/records/petty-cash/funds", fund).await;
        let id = fund["id"].as_str().expect("an id");
        let moves = |kind: &str, amount: &str| {
            json!({"fund_id": id, "transaction_type": kind, "category": "office_supplies",
                   "amount": amount, "date": "2026-03-01"})
        };
        book.post("/records/petty-cash/transactions", moves("receipt", "50"))
            .await;
        let set_aside = json!({"company_id": "c-1", "department": "Ops", "fiscal_year": "2026",
                               "approved_amount": "1000"});
        let set_aside = book
            .post("/records/appropriation-control/appropriations", set_aside)
            .await;
        book.changes_money(to_zwg()).await;

        // 50 dollars were 1325, so 1300 can still be paid out and 1400 could not
        let (status, _) = book
            .call(
                Method::POST,
                "/records/petty-cash/transactions",
                moves("payment", "1400"),
            )
            .await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
        book.post("/records/petty-cash/transactions", moves("payment", "1300"))
            .await;
        let left = book
            .get(&format!("/records/petty-cash/funds/{id}/balance"))
            .await;
        assert_eq!(left["current_balance"], json!("25.000000"), "{left}");
        let seen = book.get(&format!("/records/petty-cash/funds/{id}")).await;
        assert_eq!(seen["maximum_balance"], json!("2650.000000"), "{seen}");
        let fewer = json!({"fund_name": "Reception", "minimum_balance": "300"});
        let (status, seen) = book
            .call(
                Method::PUT,
                &format!("/records/petty-cash/funds/{id}"),
                fewer,
            )
            .await;
        assert_eq!(status, StatusCode::OK, "{seen}");
        assert_eq!(seen["fund_name"], json!("Reception"), "{seen}");
        assert_eq!(seen["maximum_balance"], json!("2650.000000"), "{seen}");

        let spent = json!({"appropriation_id": set_aside["id"], "type": "spend", "amount": "500"});
        let spent = book
            .post("/records/appropriation-control/transactions", spent)
            .await;
        assert_eq!(spent["available"], json!("26000.000000"), "{spent}");
        let held = book
            .get("/records/appropriation-control/appropriations/c-1")
            .await;
        assert_eq!(
            held["appropriations"][0]["approved_amount"],
            json!("26500.000000"),
            "{held}"
        );
        assert_eq!(
            held["appropriations"][0]["spent_amount"],
            json!("500.000000"),
            "{held}"
        );
    }
}

#[tokio::test]
async fn a_plan_is_compared_in_the_money_the_book_keeps_now() {
    let book = Book::with_a_chart().await;
    let plan = |currency: &str| {
        json!({"name": "2026", "start_date": "2026-01-01", "end_date": "2026-12-31", "currency": currency,
               "lines": [{"category": "rent", "account_number": "5000", "budgeted_amount": "100"}]})
    };
    let unsaid = book
        .post("/records/budget-register/budgets", plan(""))
        .await;
    assert_eq!(unsaid["currency"], json!("USD"));
    let foreign = book
        .post("/records/budget-register/budgets", plan("EUR"))
        .await;
    let compared = |plan: &Value| {
        let id = plan["id"].as_str().expect("an id").to_owned();
        format!("/records/budget-register/budgets/{id}/variance")
    };
    let (status, why) = book.call(Method::GET, &compared(&foreign), json!({})).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{why}");

    book.enters("2026-03-01", "5000", "1000", "40").await;
    book.changes_money(to_zwg()).await;
    book.enters("2026-03-02", "5000", "1000", "90").await;
    let answer = book.get(&compared(&unsaid)).await;
    assert_eq!(answer["currency"], json!("ZWG"), "{answer}");
    assert_eq!(answer["planned_in"], json!("USD"), "{answer}");
    assert_eq!(answer["total_budgeted"], json!("2650.000000"), "{answer}");
    assert_eq!(answer["remaining_amount"], json!("1500.000000"), "{answer}");
    let later = book
        .post("/records/budget-register/budgets", plan(""))
        .await;
    assert_eq!(later["currency"], json!("ZWG"));
}

#[tokio::test]
async fn what_was_begun_before_a_change_is_posted_in_the_money_it_was_begun_in() {
    for book in dollar_books().await {
        let run = json!({"period": "2026-02", "reference": "PAY-1", "people": [{"name": "Rudo", "items": [
            {"name": "Salary", "effect": "earning", "amount": "1000"},
            {"name": "Tax", "effect": "deduction", "held_for": "income_tax", "amount": "200"}]}]});
        let run = book.post("/accounting/pay-runs", run).await;
        let at = format!(
            "/accounting/pay-runs/{}",
            run["id"].as_str().expect("an id")
        );
        book.post(
            &format!("{at}/approve"),
            json!({"revision": run["revision"]}),
        )
        .await;
        let note = json!({"entry_date": "2026-02-10", "description": "A note", "status": "draft", "lines": [
            {"account_number": "1000", "debit": "10", "credit": "0"},
            {"account_number": "4000", "debit": "0", "credit": "10"}]});
        let note = book.post("/accounting/journal-entries", note).await;
        book.post(
            "/accounting/stock-adjustments",
            json!({"entry_date": "2026-02-11", "item": "Rice", "direction": "down", "amount": "3"}),
        )
        .await;
        book.changes_money(to_zwg()).await;

        let posted = book.post(&format!("{at}/post"), json!({})).await;
        assert_eq!(posted["status"], json!("posted"), "{posted}");
        assert_eq!(posted["currency"], json!("USD"), "{posted}");
        let again = book.post(&format!("{at}/post"), json!({})).await;
        assert_eq!(again["journal_entry_id"], posted["journal_entry_id"]);
        let runs = book.get("/accounting/payroll?period=2026-02").await;
        assert_eq!(runs[0]["gross_wages"], json!("26500.000000"), "{runs}");

        let id = note["id"].as_str().expect("an id");
        let entry = book
            .post(&format!("/accounting/journal-entries/{id}/post"), json!({}))
            .await;
        assert_eq!(entry["recorded_in"], json!("USD"), "{entry}");
        assert_eq!(book.balance("1000", "debit").await, json!("265.000000"));

        let counted = book.get("/accounting/stock-adjustments").await;
        assert_eq!(counted[0]["amount"], json!("79.500000"), "{counted}");
        let chain = book.get("/accounting/ledger/integrity").await;
        assert!(!chain.to_string().contains("\"valid\":false"), "{chain}");
    }
}

#[tokio::test]
async fn an_entry_cannot_claim_money_the_book_never_kept() {
    let book = Book::with_a_chart().await;
    let entry = |code: &str| {
        json!({"entry_date": "2026-03-01", "description": "Traded", "status": "posted", "recorded_in": code,
               "lines": [{"account_number": "1000", "debit": "2", "credit": "0"},
                         {"account_number": "4000", "debit": "0", "credit": "2"}]})
    };
    book.post("/accounting/journal-entries", entry("USD")).await;
    book.changes_money(to_zwg()).await;
    let (status, why) = book
        .call(Method::POST, "/accounting/journal-entries", entry("EUR"))
        .await;
    assert_eq!(status, StatusCode::CONFLICT, "{why}");
    book.post("/accounting/journal-entries", entry("USD")).await;
    assert_eq!(book.balance("1000", "debit").await, json!("106.000000"));
}

#[tokio::test]
async fn an_entry_in_money_the_book_used_to_keep_is_taken_back_in_that_money() {
    let book = Book::with_a_chart().await;
    let entry = |status: &str| {
        json!({"entry_date": "2026-03-01", "description": "Traded", "status": status, "recorded_in": "USD",
               "lines": [{"account_number": "1000", "debit": "2", "credit": "0"},
                         {"account_number": "4000", "debit": "0", "credit": "2"}]})
    };
    book.post("/accounting/journal-entries", entry("posted"))
        .await;
    book.changes_money(to_zwg()).await;
    let before = book.balance("1000", "debit").await;
    let later = book
        .post("/accounting/journal-entries", entry("posted"))
        .await;
    assert_eq!(later["recorded_in"], json!("USD"), "{later}");
    assert_ne!(book.balance("1000", "debit").await, before);
    let id = later["id"].as_str().expect("an id");
    let back = book
        .post(
            &format!("/accounting/journal-entries/{id}/reverse"),
            json!({}),
        )
        .await;
    // the ledger's door checks the reversal is the whole mirror, in the same money, before it is stamped
    assert_eq!(back["recorded_in"], json!("USD"), "{back}");
    assert_eq!(book.balance("1000", "debit").await, before);
    let chain = book.get("/accounting/ledger/integrity").await;
    assert!(!chain.to_string().contains("\"valid\":false"), "{chain}");
}

#[tokio::test]
async fn cash_that_was_rounded_clears_the_whole_debt_and_the_cent_is_kept_apart() {
    let book = Book::open("CAD").await;
    let receipt = |number: &str, amount: &str, cash: &str| {
        json!({"receipt_number": number, "entry_date": "2026-12-01", "amount": amount, "cash_received": cash,
               "source_type": "cash_sale", "bank_account": "1000", "payment_method": "cash"})
    };
    let path = "/accounting/cash-receipts-journal";
    let till = json!({"account_name": "Till", "account_number": "1000", "account_code": "till", "account_type": "cash",
                      "opening_balance": "0"});
    book.post("/cashbook/accounts", till).await;
    book.post(path, receipt("R-1", "12.34", "12.35")).await;
    assert_eq!(book.balance("4000", "credit").await, json!("12.340000"));
    assert_eq!(book.balance("1000", "debit").await, json!("12.350000"));
    assert_eq!(book.balance("5810", "credit").await, json!("0.010000"));

    // paying out: a bill of 10.02 is paid with 10.00, which brings two cents more
    book.post(
        "/accounting/cash-disbursements-journal",
        json!({"payment_number": "P-1", "entry_date": "2026-12-02", "amount": "10.02", "cash_paid": "10.00",
               "expense_account": "6300", "bank_account": "1000", "payment_method": "cash"}),
    )
    .await;
    assert_eq!(book.balance("1000", "debit").await, json!("2.350000"));
    assert_eq!(book.balance("5810", "credit").await, json!("0.030000"));

    // a wrong figure is not taken for rounding, and a card is never rounded
    let (status, answer) = book
        .call(Method::POST, path, receipt("R-2", "12.34", "12.30"))
        .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{answer}");
    let mut card = receipt("R-3", "12.34", "12.35");
    card["payment_method"] = json!("card");
    let (status, answer) = book.call(Method::POST, path, card).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{answer}");
}

#[tokio::test]
async fn cash_is_not_rounded_where_nobody_does() {
    let book = Book::open("USD").await;
    let till = json!({"account_name": "Till", "account_number": "1000", "account_code": "till", "account_type": "cash",
                      "opening_balance": "0"});
    book.post("/cashbook/accounts", till).await;
    let (status, answer) = book
        .call(
            Method::POST,
            "/accounting/cash-receipts-journal",
            json!({"receipt_number": "R-1", "entry_date": "2026-12-01", "amount": "12.34", "cash_received": "12.35",
                   "source_type": "cash_sale", "bank_account": "1000", "payment_method": "cash"}),
        )
        .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{answer}");
    assert!(
        answer["error"]
            .as_str()
            .is_some_and(|why| why.contains("cash is paid in for USD")),
        "{answer}"
    );
}

#[tokio::test]
async fn a_till_keeps_every_place_of_its_money() {
    let book = Book::open("KWD").await;
    let device = json!({"device_id": "T-1", "device_name": "Till one", "name": "Till one", "device_type": "terminal", "location_id": "L-1"});
    book.post("/pos-integration/devices", device).await;
    let taking = json!({"transaction_id": "X-1", "device_id": "T-1", "transaction_type": "sale",
                        "total_amount": "1.234", "payment_method": "cash"});
    let kept = book.post("/pos-integration/transactions", taking).await;
    assert_eq!(kept["total_amount"], json!("1.234"));
}

#[tokio::test]
async fn a_report_in_whole_yen_is_not_divided_by_a_hundred() {
    let book = Book::open("JPY").await;
    let path = "/pos-integration/integrations/stripe/webhook";
    let report = |currency: &str| {
        json!({"id": format!("pi-{currency}"), "amount": 1500, "currency": currency,
               "metadata": {"device_id": "T-1"}})
    };
    book.post(path, report("jpy")).await;
    let all = book.get("/pos-metrics").await;
    assert_eq!(all["total_amount_processed"], json!("1500.00"));
    let (status, answer) = book.call(Method::POST, path, report("usd")).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{answer}");
}

#[tokio::test]
async fn a_community_may_keep_money_of_its_own() {
    let book = Book::open("USD").await;
    let hours = |code: &str, minutes: Value| {
        json!({"code": code, "name": "Village hours", "decimal_places": 2, "kind": "time_based",
               "community": "Harare Traders", "minutes": minutes})
    };
    let kept = book.post("/currencies", hours("hours", json!(60))).await;
    assert_eq!(
        kept["identity"],
        json!("community/harare-traders.HOURS"),
        "{kept}"
    );
    assert_eq!(kept["minutes"], json!("60"));
    assert_eq!(kept["symbol"], json!("HOURS"));
    // what an hour is worth in dollars is for the Book to say
    let asked = json!({"amount": "1", "from_currency": "HOURS", "to_currency": "USD"});
    let (status, answer) = book.call(Method::POST, "/convert", asked).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{answer}");
    assert!(answer.to_string().contains("No exchange rate"), "{answer}");
    for wrong in [
        hours("ZAR", json!(60)),
        hours("WORK", json!(0)),
        hours("H!", json!(60)),
        json!({"code": "WORK", "name": "Work", "decimal_places": 2, "kind": "local"}),
        json!({"code": "WORK", "name": "Work", "decimal_places": 2, "kind": "something"}),
        json!({"code": "WORK", "kind": "local", "community": "Harare Traders"}),
    ] {
        let (status, answer) = book.call(Method::POST, "/currencies", wrong.clone()).await;
        assert_eq!(
            status,
            StatusCode::UNPROCESSABLE_ENTITY,
            "{wrong}: {answer}"
        );
    }
}

#[tokio::test]
async fn a_token_is_known_by_its_contract_and_is_never_the_dollar() {
    let book = Book::open("USD").await;
    let token = json!({"code": "USDX", "name": "Dollar token", "decimal_places": 6, "kind": "stablecoin",
                       "network": "Ethereum", "contract": "0xAB01", "follows": "USD"});
    let kept = book.post("/currencies", token.clone()).await;
    assert_eq!(kept["identity"], json!("digital/ethereum.0xab01"));
    assert_eq!(kept["follows"], json!("USD"));
    let asked = json!({"amount": "1", "from_currency": "USDX", "to_currency": "USD"});
    let (status, answer) = book.call(Method::POST, "/convert", asked).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{answer}");
    assert!(answer.to_string().contains("No exchange rate"), "{answer}");

    // the money of a known network needs no more than its code
    let coin = json!({"code": "BTC", "kind": "native", "network": "bitcoin"});
    let kept = book.post("/currencies", coin).await;
    assert_eq!(
        (&kept["name"], &kept["decimal_places"]),
        (&json!("Bitcoin"), &json!(8))
    );
    for (field, value) in [
        ("contract", json!("")),
        ("follows", json!("nothing")),
        ("network", json!("")),
    ] {
        let mut wrong = token.clone();
        wrong["code"] = json!("OTHER");
        wrong[field] = value;
        let (status, answer) = book.call(Method::POST, "/currencies", wrong).await;
        assert_eq!(
            status,
            StatusCode::UNPROCESSABLE_ENTITY,
            "{field}: {answer}"
        );
    }
}

#[tokio::test]
async fn the_catalogue_tells_signs_and_other_names() {
    let book = Book::open("USD").await;
    let all = book.get("/currencies/catalogue").await;
    let find = |code: &str| {
        let rows = all["currencies"].as_array().expect("rows");
        rows.iter()
            .find(|row| row["code"] == code)
            .cloned()
            .expect("a currency")
    };
    let naira = find("NGN");
    assert_eq!(naira["digital_forms"], json!(["eNaira"]));
    let dollar = find("USD");
    assert_eq!(
        (&dollar["symbol"], &dollar["short_symbol"]),
        (&json!("US$"), &json!("$"))
    );
    assert!(find("GBP")["other_names"]
        .as_array()
        .expect("names")
        .contains(&json!("livre sterling")));
    let dinar = find("KWD");
    assert_eq!(
        (&dinar["symbol"], &dinar["short_symbol"]),
        (&json!("KWD"), &Value::Null)
    );
    // a currency added without a sign gets its own
    let gold = book.post("/currencies", json!({"code": "ZWG"})).await;
    assert_eq!(gold["symbol"], json!("ZiG"));
}
