#![forbid(unsafe_code)]
//! A sale recorded as events before it is posted, over HTTP: ordered, delivered, accepted, corrected, and read as known on a day.

use std::sync::Arc;

use axum::body::Body;
use axum::http::{Method, Request, StatusCode};
use serde_json::{json, Value};
use store::fake::MemoryGraph;
use tower::ServiceExt;

const ROOT: &str = "/accounting/economic-events";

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
async fn a_sale_is_recorded_as_events_and_nothing_is_posted() {
    let router = vimbai_api::records::router(Arc::new(MemoryGraph::new()));
    let (status, _) = call(
        &router,
        Method::POST,
        "/accounting/sale-terms",
        json!({"number": "S-1", "customer": "Chipo Moyo", "description": "widgets", "price": "25", "currency": "USD",
               "instalments": 1, "first_due": "2027-02-28", "from": "2026-12-01"}),
        "book-1",
    )
    .await;
    assert_eq!(status, 200);
    let ordered = json!({"reference": "O-1", "kind": "order", "day": "2026-12-01", "counterparty": "Chipo Moyo",
                         "sale": "S-1", "resource": "widget", "quantity": "10"});
    let (status, first) = call(&router, Method::POST, ROOT, ordered.clone(), "book-1").await;
    assert_eq!(
        (status, first["admission"].clone()),
        (200, json!("new")),
        "{first}"
    );
    let (status, again) = call(&router, Method::POST, ROOT, ordered, "book-1").await;
    assert_eq!(
        (status, again["admission"].clone()),
        (200, json!("repeat")),
        "{again}"
    );
    let (status, delivered) = call(
        &router,
        Method::POST,
        ROOT,
        json!({"reference": "D-1", "kind": "delivery", "day": "2026-12-02", "counterparty": "Chipo Moyo",
               "sale": "S-1", "resource": "widget", "quantity": "7"}),
        "book-1",
    )
    .await;
    assert_eq!(status, 200, "{delivered}");
    let (status, refused) = call(
        &router,
        Method::POST,
        ROOT,
        json!({"kind": "delivery", "day": "2026-12-02", "counterparty": "Chipo Moyo", "resource": "widget",
               "quantity": "7", "amount": "17.50", "currency": "USD"}),
        "book-1",
    )
    .await;
    assert_eq!(status, 422, "{refused}");
    let (status, read) = call(
        &router,
        Method::GET,
        &format!("{ROOT}?sale=S-1"),
        Value::Null,
        "book-1",
    )
    .await;
    assert_eq!(status, 200, "{read}");
    assert_eq!(read["events"].as_array().map(Vec::len), Some(2), "{read}");
    assert_eq!(read["orders"][0]["still_to_deliver"], json!("3"), "{read}");
    assert_eq!(read["events"][0]["posted"], json!(false), "{read}");
    let (status, elsewhere) = call(&router, Method::GET, ROOT, Value::Null, "book-2").await;
    assert_eq!(status, 200);
    assert_eq!(elsewhere["events"], json!([]), "{elsewhere}");
}
