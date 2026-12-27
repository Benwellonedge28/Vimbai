#![forbid(unsafe_code)]
//! graphql-service over HTTP: one POST body carrying a query, answered field by field.

use axum::body::Body;
use axum::http::{Method, Request, StatusCode};
use serde_json::{json, Value};
use std::sync::Arc;
use store::fake::MemoryGraph;
use tower::ServiceExt;

fn router() -> axum::Router {
    vimbai_api::records::router(Arc::new(MemoryGraph::new()))
}

async fn ask(router: &axum::Router, body: Value) -> (StatusCode, Value) {
    send(router, "/graphql", body).await
}

async fn send(router: &axum::Router, uri: &str, body: Value) -> (StatusCode, Value) {
    let request = Request::builder()
        .method(Method::POST)
        .uri(uri)
        .header("content-type", "application/json")
        .header("x-user-id", "user-1")
        .header("x-book-id", "book-1")
        .body(Body::from(body.to_string()))
        .unwrap();
    let response = router.clone().oneshot(request).await.unwrap();
    let status = response.status();
    let bytes = axum::body::to_bytes(response.into_body(), 1_000_000)
        .await
        .unwrap();
    (
        status,
        serde_json::from_slice(&bytes).unwrap_or(Value::Null),
    )
}

/// One query that must be answered without an error.
async fn data(router: &axum::Router, query: &str) -> Value {
    let (status, answer) = ask(router, json!({ "query": query })).await;
    assert_eq!(status, StatusCode::OK, "{answer}");
    assert!(answer.get("errors").is_none(), "{answer}");
    answer["data"].clone()
}

async fn refusal(router: &axum::Router, query: &str) -> String {
    let (_, answer) = ask(router, json!({ "query": query })).await;
    answer["errors"][0]["message"]
        .as_str()
        .unwrap_or_else(|| panic!("a refusal was expected: {answer}"))
        .to_string()
}

fn entry(debit: &str, credit: &str, status: &str) -> String {
    format!(
        "mutation {{ create_journal_entry(input: {{entry_date: \"2026-11-13\", description: \"d\", \
         source_module: \"manual\", status: \"{status}\", reference_number: \"r-1\", lines: [\
         {{account_number: \"6000\", description: \"Adverts\", debit: {debit}, credit: 0}}, \
         {{account_number: \"1001\", description: \"Cash\", debit: 0, credit: {credit}}}]}}) \
         {{ success message id }} }}"
    )
}

#[tokio::test]
async fn an_empty_book_answers_nothing_made_up() {
    let router = router();
    let answer = data(
        &router,
        "{ accounts { id } journal_entries { id } transactions { id } budgets { id } alerts { id } \
         notifications(user_id: \"user-1\") { id } }",
    )
    .await;
    for name in [
        "accounts",
        "journal_entries",
        "transactions",
        "budgets",
        "alerts",
        "notifications",
    ] {
        assert_eq!(answer[name], json!([]), "{name}");
    }
    for asked in [
        "{ account(id: \"acc-001\") { id } }",
        "{ journal_entry(id: \"je-001\") { id } }",
        "mutation { resolve_alert(id: \"alert-001\") { success } }",
        "mutation { mark_notification_read(id: \"notif-001\") { success } }",
        "mutation { update_account(id: \"acc-001\", input: {name: \"n\"}) { success } }",
        "mutation { create_transaction(input: {amount: 1}) { success } }",
        "{ notifications(user_id: \"user-2\") { id } }",
    ] {
        refusal(&router, asked).await;
    }
}

#[tokio::test]
async fn what_is_changed_here_is_what_is_read_here() {
    let router = router();
    for (number, name, kind, side) in [
        ("1001", "Cash", "asset", "debit"),
        ("6000", "Advertising", "expense", "debit"),
    ] {
        let made = data(
            &router,
            &format!(
                "mutation {{ create_account(input: {{name: \"{name}\", account_number: \"{number}\", \
                 account_type: \"{kind}\", normal_balance: \"{side}\"}}) {{ success id }} }}"
            ),
        )
        .await;
        assert_eq!(made["create_account"]["success"], json!(true));
    }

    let out = data(&router, &entry("100.01", "100", "posted")).await;
    assert_eq!(out["create_journal_entry"]["success"], json!(false));
    let amount = "12345678901234567890.05";
    let posted = data(&router, &entry(amount, amount, "posted")).await;
    let id = posted["create_journal_entry"]["id"].as_str().unwrap();

    let read = data(
        &router,
        &format!(
            "{{ journal_entry(id: \"{id}\") {{ total_debit is_balanced lines {{ account_number credit }} }} }}"
        ),
    )
    .await;
    assert_eq!(read["journal_entry"]["total_debit"], json!(amount));
    assert_eq!(read["journal_entry"]["is_balanced"], json!(true));

    // the cash went below nothing, to the last digit
    let cash = data(
        &router,
        "{ accounts(account_type: \"asset\") { id name balance } }",
    )
    .await;
    assert_eq!(cash["accounts"].as_array().map(Vec::len), Some(1));
    assert_eq!(cash["accounts"][0]["balance"], json!(format!("-{amount}")));

    let cash_id = cash["accounts"][0]["id"].as_str().unwrap();
    data(
        &router,
        &format!(
            "mutation {{ update_account(id: \"{cash_id}\", input: {{name: \"Till\"}}) {{ id }} }}"
        ),
    )
    .await;
    let renamed = data(
        &router,
        &format!("{{ account(id: \"{cash_id}\") {{ name }} }}"),
    )
    .await;
    assert_eq!(renamed["account"]["name"], json!("Till"));

    // a plan is held against what the ledger says was spent
    let plan = json!({"name": "Marketing", "start_date": "2026-01-01", "end_date": "2026-12-31", "currency": "USD",
        "lines": [{"category": "marketing", "account_number": "6000", "budgeted_amount": "20000000000000000000"}]});
    let (status, said) = send(&router, "/records/budget-register/budgets", plan).await;
    assert_eq!(status, StatusCode::OK, "{said}");
    let budgets = data(
        &router,
        "{ budgets { name category allocated_amount spent_amount remaining_amount } }",
    )
    .await;
    assert_eq!(
        budgets["budgets"][0],
        json!({"name": "Marketing", "category": "marketing",
               "allocated_amount": "20000000000000000000.000000",
               "spent_amount": "12345678901234567890.050000",
               "remaining_amount": "7654321098765432109.950000"})
    );

    let statement = data(
        &router,
        "{ financial_statements(statement_type: \"trial_balance\", end_date: \"2026-12-31\") { content } }",
    )
    .await;
    let content = statement["financial_statements"][0]["content"]
        .as_str()
        .unwrap();
    assert!(content.contains(amount), "{content}");
    let unknown = "{ financial_statements(statement_type: \"horoscope\") { content } }";
    assert!(refusal(&router, unknown).await.contains("income_statement"));

    // a notice that is read here is read
    let notice =
        json!({"type": "system", "title": "Hello", "message": "m", "recipients": ["user-1"]});
    let (status, said) = send(&router, "/notifications", notice).await;
    assert!(status.is_success(), "{said}");
    let unread = "{ notifications(user_id: \"user-1\", unread_only: true) { id title is_read } }";
    let held = data(&router, unread).await;
    assert_eq!(held["notifications"][0]["title"], json!("Hello"));
    let notice = held["notifications"][0]["id"].as_str().unwrap();
    data(
        &router,
        &format!("mutation {{ mark_notification_read(id: \"{notice}\") {{ success }} }}"),
    )
    .await;
    assert_eq!(data(&router, unread).await["notifications"], json!([]));
}

#[tokio::test]
async fn a_rate_is_the_one_the_book_has() {
    let router = router();
    let codes = data(&router, "{ currencies { code } }").await;
    assert!(codes["currencies"]
        .as_array()
        .is_some_and(|all| all.contains(&json!({"code": "GBP"}))));

    let stated = json!({"from_currency": "USD", "to_currency": "GBP", "rate": "0.8"});
    let (status, said) = send(&router, "/rates", stated).await;
    assert!(status.is_success(), "{said}");
    let asked = "exchange_rate(from_currency: \"USD\", to_currency: \"GBP\")";
    // an alias is refused rather than answered under a name the client chose
    assert!(refusal(&router, &format!("{{ known: {asked} }}"))
        .await
        .contains("aliases"));
    let rate = data(&router, &format!("{{ {asked} }}")).await;
    assert_eq!(rate["exchange_rate"], json!("0.80"));

    // a pair the Book has no rate for is refused
    let unknown = "mutation { convert_currency(input: {from_currency: \"USD\", to_currency: \"ZAR\", amount: 12.5}) \
                   { converted_amount rate_used } }";
    assert_eq!(
        refusal(&router, unknown).await,
        "No exchange rate found for USD to ZAR"
    );
}
