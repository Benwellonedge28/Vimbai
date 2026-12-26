#![forbid(unsafe_code)]
//! A pay run over HTTP: opened, approved, put into the books, and read back.

use axum::body::Body;
use axum::http::{Request, StatusCode};
use serde_json::{json, Value};
use std::sync::Arc;
use store::{fake::MemoryGraph, BookScope};
use tower::ServiceExt;

struct Book(axum::Router);

impl Book {
    fn business() -> Self {
        let graph = Arc::new(MemoryGraph::new());
        let scope = BookScope::new("user-1", "book-1");
        accounting::chart::seed_opening_chart(graph.as_ref(), &scope, "business").expect("a chart");
        Self(vimbai_api::records::router(graph))
    }

    async fn ask(&self, method: &str, path: &str, body: Value) -> (StatusCode, Value) {
        self.ask_as("book-1", method, path, body).await
    }

    async fn ask_as(
        &self,
        book: &str,
        method: &str,
        path: &str,
        body: Value,
    ) -> (StatusCode, Value) {
        let request = Request::builder()
            .method(method)
            .uri(format!("/accounting/pay-runs{path}"))
            .header("content-type", "application/json")
            .header("x-user-id", "user-1")
            .header("x-book-id", book)
            .body(Body::from(body.to_string()))
            .expect("a request");
        let response = self.0.clone().oneshot(request).await.expect("an answer");
        let status = response.status();
        let bytes = axum::body::to_bytes(response.into_body(), 1_000_000)
            .await
            .expect("a body");
        (
            status,
            serde_json::from_slice(&bytes).unwrap_or(Value::Null),
        )
    }
}

fn november() -> Value {
    json!({"period": "2026-11", "reference": "PAY 2026/11", "people": [{"name": "Rudo", "items": [
        {"name": "Salary", "effect": "earning", "amount": "1000.00"},
        {"name": "Tax", "effect": "deduction", "held_for": "income_tax", "percent": "12.5"}]}]})
}

#[tokio::test]
async fn a_run_is_opened_approved_posted_and_read_back() {
    let book = Book::business();
    let (status, run) = book.ask("POST", "", november()).await;
    assert_eq!(status, StatusCode::OK, "{run}");
    assert_eq!(run["totals"]["net"], json!("875.000000"));
    let path = format!("/{}", run["id"].as_str().expect("an id"));

    let (status, _) = book.ask("POST", &format!("{path}/post"), json!({})).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "not approved yet");

    let mut change = november();
    change["people"][0]["items"][0]["amount"] = json!("1200.00");
    change["revision"] = run["revision"].clone();
    let (status, changed) = book.ask("PUT", &path, change).await;
    assert_eq!(status, StatusCode::OK, "{changed}");

    let approve = format!("{path}/approve");
    let stale = json!({"revision": run["revision"]});
    let (status, _) = book.ask("POST", &approve, stale).await;
    assert_eq!(status, StatusCode::CONFLICT, "the figures moved on");
    let now = json!({"revision": changed["revision"]});
    let (status, _) = book.ask("POST", &approve, now).await;
    assert_eq!(status, StatusCode::OK);

    let (status, posted) = book.ask("POST", &format!("{path}/post"), json!({})).await;
    assert_eq!(status, StatusCode::OK, "{posted}");
    assert_eq!(posted["status"], json!("posted"));
    let (_, read) = book.ask("GET", &path, json!({})).await;
    assert_eq!(read, posted);
    let (_, listed) = book.ask("GET", "?period=2026-11", json!({})).await;
    assert_eq!(listed[0]["totals"]["net"], json!("1050.000000"));

    let revision = json!({"revision": posted["revision"]});
    let (status, _) = book.ask("POST", &format!("{path}/cancel"), revision).await;
    assert_eq!(
        status,
        StatusCode::UNPROCESSABLE_ENTITY,
        "it is in the books"
    );
}

#[tokio::test]
async fn another_book_cannot_see_or_move_a_run() {
    let book = Book::business();
    let (_, run) = book.ask("POST", "", november()).await;
    let path = format!("/{}", run["id"].as_str().expect("an id"));
    for (method, path) in [
        ("GET", path.clone()),
        ("PUT", path.clone()),
        ("POST", format!("{path}/approve")),
        ("POST", format!("{path}/cancel")),
        ("POST", format!("{path}/post")),
    ] {
        let mut body = november();
        body["revision"] = run["revision"].clone();
        let (status, answer) = book.ask_as("book-2", method, &path, body).await;
        assert_eq!(status, StatusCode::NOT_FOUND, "{method} {path}: {answer}");
    }
}
