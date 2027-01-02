#![forbid(unsafe_code)]
//! The groups of a Book's accounts, over HTTP: make them, put accounts in them, read their totals on a day.

use std::sync::Arc;

use axum::body::Body;
use axum::http::{Method, Request, StatusCode};
use serde_json::{json, Value};
use store::fake::MemoryGraph;
use tower::ServiceExt;

const ROOT: &str = "/accounting/account-groups";

async fn call(
    router: &axum::Router,
    method: Method,
    path: &str,
    body: Value,
    book: &str,
) -> (u16, Value) {
    let request = Request::builder()
        .method(method)
        .uri(path)
        .header("content-type", "application/json")
        .header("x-user-id", "user-1")
        .header("x-book-id", book)
        .body(Body::from(body.to_string()))
        .unwrap();
    let response = router.clone().oneshot(request).await.unwrap();
    let status: StatusCode = response.status();
    let bytes = axum::body::to_bytes(response.into_body(), 4_000_000)
        .await
        .unwrap();
    let answer = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
    (status.as_u16(), answer)
}

#[tokio::test]
async fn a_bookkeeper_groups_accounts_and_reads_the_totals() {
    let router = vimbai_api::records::router(Arc::new(MemoryGraph::new()));
    let (status, _) = call(
        &router,
        Method::POST,
        "/accounting/accounts",
        json!({"account_number": "1000", "name": "Cash", "account_type": "asset", "normal_balance": "debit"}),
        "book-1",
    )
    .await;
    assert!(status < 300, "{status}");
    let (status, assets) = call(
        &router,
        Method::POST,
        ROOT,
        json!({"code": "A", "name": "Assets", "from": "2026-01-01"}),
        "book-1",
    )
    .await;
    assert_eq!(status, 200, "{assets}");
    let (status, current) = call(
        &router,
        Method::POST,
        ROOT,
        json!({"code": "A1", "name": "Current assets", "parent_code": "A", "from": "2026-01-01"}),
        "book-1",
    )
    .await;
    assert_eq!(status, 200, "{current}");
    let (status, placed) = call(
        &router,
        Method::POST,
        &format!("{ROOT}/place"),
        json!({"account_number": "1000", "group_code": "A1", "from": "2026-01-01"}),
        "book-1",
    )
    .await;
    assert_eq!(status, 200, "{placed}");
    let (status, looped) = call(
        &router,
        Method::POST,
        &format!("{ROOT}/change"),
        json!({"code": "A", "parent_code": "A1", "from": "2026-02-01"}),
        "book-1",
    )
    .await;
    assert_eq!(status, 422, "{looped}");
    let (status, read) = call(
        &router,
        Method::GET,
        &format!("{ROOT}?date=2026-06-30"),
        Value::Null,
        "book-1",
    )
    .await;
    assert_eq!(status, 200, "{read}");
    let groups = read["groups"].as_array().expect("groups");
    assert_eq!(groups.len(), 2, "{read}");
    assert_eq!(groups[1]["accounts"], json!(["1000"]));
    let (status, refused) = call(
        &router,
        Method::DELETE,
        &format!("{ROOT}/{}", assets["key"].as_str().expect("a key")),
        Value::Null,
        "book-1",
    )
    .await;
    assert_eq!(status, 422, "{refused}");
    let (status, elsewhere) = call(&router, Method::GET, ROOT, Value::Null, "book-2").await;
    assert_eq!(status, 200, "{elsewhere}");
    assert_eq!(elsewhere["groups"], json!([]));
}
