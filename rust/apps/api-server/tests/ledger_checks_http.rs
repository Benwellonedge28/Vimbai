#![forbid(unsafe_code)]
//! The ledger services' reads, through the engine: a Book's integrity checked by every rule, its records searched for
//! trouble, its lines queried and paged, an account's statement, the Book as known on a day, rows reconciled and an entry
//! traced. A Book is opened the way the app opens one and one entry is posted through the journal, so each read answers
//! over what a person actually recorded.
use std::sync::Arc;

use axum::body::Body;
use axum::http::{Method, Request, StatusCode};
use serde_json::{json, Value};
use store::fake::MemoryGraph;
use tower::ServiceExt;

struct Walk {
    router: axum::Router,
    user: String,
    book: String,
}

impl Walk {
    fn stranger() -> Self {
        Self {
            router: vimbai_api::records::router(Arc::new(MemoryGraph::new())),
            user: String::new(),
            book: String::new(),
        }
    }

    async fn call(&self, method: Method, path: &str, body: Option<Value>) -> (StatusCode, Value) {
        let mut builder = Request::builder()
            .method(method)
            .uri(path)
            .header("content-type", "application/json");
        if !self.user.is_empty() {
            builder = builder.header("x-user-id", &self.user);
        }
        if !self.book.is_empty() {
            builder = builder.header("x-book-id", &self.book);
        }
        let body = match body {
            Some(value) => Body::from(value.to_string()),
            None => Body::empty(),
        };
        let response = self
            .router
            .clone()
            .oneshot(builder.body(body).unwrap())
            .await
            .unwrap();
        let status = response.status();
        let bytes = axum::body::to_bytes(response.into_body(), 4_000_000)
            .await
            .unwrap();
        (
            status,
            serde_json::from_slice(&bytes).unwrap_or(Value::Null),
        )
    }

    /// A person opens a Book: the chart, the measures and the rules come with it.
    async fn open_a_book() -> Self {
        let mut walk = Self::stranger();
        let (status, made) = walk
            .call(
                Method::POST,
                "/identity/users/register",
                Some(
                    json!({"email": "trader@example.com", "password": "Str0ng-pass-9",
                            "first_name": "Trader"}),
                ),
            )
            .await;
        assert!(status.is_success(), "a person registers: {made}");
        walk.user = made["id"].as_str().expect("an id").to_string();

        let (status, book) = walk
            .call(
                Method::POST,
                "/books",
                Some(json!({"name": "The Trade", "currency": "USD", "tier": "business"})),
            )
            .await;
        assert!(status.is_success(), "a Book opens: {book}");
        walk.book = book["book"]["id"].as_str().expect("a Book").to_string();
        walk
    }
}

/// Two accounts of the opened Book's chart: the first asset and the first revenue account.
async fn two_accounts(walk: &Walk) -> (String, String) {
    let (status, chart) = walk.call(Method::GET, "/accounting/accounts", None).await;
    assert!(status.is_success(), "the chart answers: {chart}");
    let rows = chart
        .as_array()
        .cloned()
        .or_else(|| chart["accounts"].as_array().cloned())
        .expect("a chart");
    let first = |kind: &str| {
        rows.iter()
            .find(|row| row["account_type"] == json!(kind) && row["is_header"] != json!(true))
            .and_then(|row| row["account_number"].as_str())
            .unwrap_or_else(|| panic!("the chart holds an {kind} account: {chart}"))
            .to_owned()
    };
    (first("asset"), first("revenue"))
}

#[tokio::test]
async fn a_posted_entry_is_checked_queried_stated_and_traced() {
    let walk = Walk::open_a_book().await;
    let (asset, revenue) = two_accounts(&walk).await;
    let (status, entry) = walk
        .call(
            Method::POST,
            "/accounting/journal-entries",
            Some(json!({"entry_date": "2026-03-02", "description": "a cash sale", "status": "posted", "lines": [
                {"account_number": asset, "debit": "120.50", "credit": "0"},
                {"account_number": revenue, "debit": "0", "credit": "120.50"}
            ]})),
        )
        .await;
    assert!(status.is_success(), "the entry posts: {entry}");
    let entry_id = entry["id"]
        .as_str()
        .or_else(|| entry["entry"]["id"].as_str())
        .expect("an entry id")
        .to_owned();

    let (status, checks) = walk
        .call(Method::GET, "/accounting/ledger/checks", None)
        .await;
    assert_eq!(status, StatusCode::OK, "{checks}");
    assert_eq!(checks["failed"], 0, "{checks:#}");
    assert!(checks["checks"]
        .as_array()
        .unwrap()
        .iter()
        .any(|one| one["check"] == "trial_balance" && one["outcome"] == "pass"));

    let (status, found) = walk
        .call(Method::GET, "/accounting/ledger/diagnostics", None)
        .await;
    assert_eq!(status, StatusCode::OK, "{found}");
    assert_eq!(found["findings"], 0, "{found:#}");

    let (status, lines) = walk
        .call(
            Method::POST,
            "/accounting/ledger/query",
            Some(json!({"accounts": [asset], "page_size": 10})),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{lines}");
    assert_eq!(lines["matched"], 1, "{lines:#}");

    let (status, statement) = walk
        .call(
            Method::GET,
            &format!(
                "/accounting/ledger/accounts/{asset}/statement?from=2026-03-01&until=2026-04-01"
            ),
            None,
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{statement}");
    assert_eq!(
        statement["lines"].as_array().unwrap().len(),
        1,
        "{statement:#}"
    );

    let (status, known) = walk
        .call(Method::GET, "/accounting/ledger/as-known?from=2026-03-01&until=2026-04-01&known_by=2000-01-01T00:00:00Z", None)
        .await;
    assert_eq!(status, StatusCode::OK, "{known}");
    assert!(
        known["entries"].as_array().unwrap().is_empty(),
        "nothing was recorded by 2000: {known:#}"
    );

    let (status, traced) = walk
        .call(
            Method::GET,
            &format!("/accounting/ledger/entries/{entry_id}/trace"),
            None,
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{traced}");
    assert_eq!(traced["reached"], json!([entry_id]));

    let (status, matched) = walk
        .call(
            Method::POST,
            "/accounting/ledger/reconcile",
            Some(json!({
                "left": [{"id": "book-1", "date": "2026-03-02", "currency": "USD", "amount": "120.50", "reference": "R1"}],
                "right": [{"id": "bank-1", "date": "2026-03-02", "currency": "USD", "amount": "120.50", "reference": "r 1"}]
            })),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{matched}");
    assert_eq!(matched["matched"][0]["by"], "reference", "{matched:#}");
}

#[tokio::test]
async fn nobody_reads_a_book_without_saying_whose_it_is() {
    let walk = Walk::stranger();
    let (status, _) = walk
        .call(Method::GET, "/accounting/ledger/checks", None)
        .await;
    assert!(status.is_client_error());
}
