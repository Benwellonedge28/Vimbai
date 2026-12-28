#![forbid(unsafe_code)]
//! Entries that come back by themselves, over HTTP.

use std::sync::Arc;

use axum::body::Body;
use axum::http::{Method, Request, StatusCode};
use serde_json::{json, Value};
use store::fake::MemoryGraph;
use tower::ServiceExt;

const ROOT: &str = "/accounting/repeating-entries";

async fn call(router: &axum::Router, method: Method, path: &str, body: Value) -> (u16, Value) {
    let request = Request::builder()
        .method(method)
        .uri(path)
        .header("content-type", "application/json")
        .header("x-user-id", "user-1")
        .header("x-book-id", "book-1")
        .body(Body::from(body.to_string()))
        .unwrap();
    let response = router.clone().oneshot(request).await.unwrap();
    let status: StatusCode = response.status();
    let bytes = axum::body::to_bytes(response.into_body(), 1_000_000)
        .await
        .unwrap();
    let answer = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
    (status.as_u16(), answer)
}

#[tokio::test]
async fn rent_is_written_down_once_posted_when_due_left_out_and_stopped() {
    let graph = Arc::new(MemoryGraph::new());
    let scope = store::BookScope::new("user-1", "book-1");
    accounting::chart::seed_opening_chart(graph.as_ref(), &scope, "business").unwrap();
    let accounts = accounting::ledger_book::list_accounts(graph.as_ref(), &scope).unwrap();
    let of = |kind: &str| {
        let mut rows = accounts.as_array().unwrap().iter();
        let row = rows.find(|row| {
            let own = row["account_type"].as_str().unwrap();
            own.eq_ignore_ascii_case(kind)
        });
        row.unwrap()["account_number"].clone()
    };
    let router = vimbai_api::records::router(graph.clone());
    let get = |path: String| {
        let router = router.clone();
        async move { call(&router, Method::GET, &path, Value::Null).await }
    };
    let send = |path: String, body: Value| {
        let router = router.clone();
        async move { call(&router, Method::POST, &path, body).await }
    };

    // it was due once in the past, and the last time is long gone as well
    let mut rent = json!({
        "description": "Rent", "unit": "month", "first_date": "2026-01-31", "times": 2,
        "lines": [
            {"account_number": of("expense"), "debit": "123456789012345678.50", "credit": "0"},
            {"account_number": of("asset"), "debit": "0", "credit": "123456789012345678.50"},
        ],
    });
    let (status, kept) = send(ROOT.into(), rent.clone()).await;
    assert_eq!(status, 200, "{kept}");
    let id = kept["id"].as_str().unwrap().to_owned();
    let (_, shown) = get(ROOT.into()).await;
    let waiting = &shown["entries"][0]["waiting"];
    assert_eq!(waiting[1]["date"], json!("2026-02-28"), "{shown}");

    let february = json!({"date": "2026-02-28"});
    let (status, answer) = send(format!("{ROOT}/{id}/skip"), february).await;
    assert_eq!(status, 200, "{answer}");
    let (status, made) = send(format!("{ROOT}/post"), json!({})).await;
    assert_eq!(status, 200, "{made}");
    assert_eq!(made["posted"].as_array().unwrap().len(), 1);
    let (_, made) = send(format!("{ROOT}/post"), json!({})).await;
    assert_eq!(made["posted"], json!([]));
    let (_, entries) = get("/accounting/journal-entries".into()).await;
    let entries = entries.as_array().unwrap();
    assert_eq!(entries.len(), 1);
    assert_eq!(
        entries[0]["lines"][0]["debit"],
        json!("123456789012345678.500000")
    );

    assert_eq!(send(format!("{ROOT}/{id}/stop"), json!({})).await.0, 200);
    assert_eq!(send(format!("{ROOT}/{id}/stop"), json!({})).await.0, 422);
    assert_eq!(send(format!("{ROOT}/nobody/stop"), json!({})).await.0, 404);
    rent["unit"] = json!("sometimes");
    assert_eq!(send(ROOT.into(), rent).await.0, 422);

    // the Book was given the rule that posts them, once
    let (_, rules) = get("/automation/rules".into()).await;
    let rules = rules.as_array().cloned().unwrap_or_default();
    let own = rules
        .iter()
        .filter(|one| one["name"] == json!("Post repeating entries"));
    assert_eq!(own.count(), 1, "{rules:?}");
}
