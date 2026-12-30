#![forbid(unsafe_code)]
//! The terms of a sale paid over several months, over HTTP: stated, amended from a day, and read as known on another.

use std::sync::Arc;

use axum::body::Body;
use axum::http::{Method, Request, StatusCode};
use serde_json::{json, Value};
use store::fake::MemoryGraph;
use tower::ServiceExt;

const ROOT: &str = "/accounting/sale-terms";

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
async fn a_sale_over_six_months_is_stated_amended_and_read_as_it_was_known() {
    let router = vimbai_api::records::router(Arc::new(MemoryGraph::new()));
    let van = json!({
        "number": "S-1", "customer": "Chipo Moyo", "description": "a delivery van", "price": "6000",
        "currency": "USD", "instalments": 6, "first_due": "2027-01-31", "from": "2026-12-01",
    });
    let (status, stated) = call(&router, Method::POST, ROOT, van, "book-1").await;
    assert_eq!(status, 200, "{stated}");
    assert_eq!(
        stated["schedule"].as_array().map(Vec::len),
        Some(6),
        "{stated}"
    );
    assert_eq!(
        stated["schedule"][1]["due"],
        json!("2027-02-28"),
        "{stated}"
    );
    let (status, refused) = call(
        &router,
        Method::POST,
        ROOT,
        json!({"number": "S-2", "customer": "Tariro", "description": "a stove", "price": "10.005", "currency": "USD", "instalments": 2, "first_due": "2027-01-31"}),
        "book-1",
    )
    .await;
    assert_eq!(status, 422, "{refused}");
    let (status, amended) = call(
        &router,
        Method::POST,
        ROOT,
        json!({"number": "S-1", "price": "5400", "from": "2027-04-01", "reshape": "spread"}),
        "book-1",
    )
    .await;
    assert_eq!(status, 200, "{amended}");
    let (status, april) = call(
        &router,
        Method::GET,
        &format!("{ROOT}?number=S-1&date=2027-04-15"),
        Value::Null,
        "book-1",
    )
    .await;
    assert_eq!(status, 200, "{april}");
    assert_eq!(april["terms"]["revision"], json!(2), "{april}");
    assert_eq!(april["terms"]["price"], json!("5400.00"), "{april}");
    let (status, march) = call(
        &router,
        Method::GET,
        &format!("{ROOT}?number=S-1&date=2027-03-15"),
        Value::Null,
        "book-1",
    )
    .await;
    assert_eq!(status, 200, "{march}");
    assert_eq!(march["terms"]["revision"], json!(1), "{march}");
    let (status, list) = call(&router, Method::GET, ROOT, Value::Null, "book-1").await;
    assert_eq!(status, 200, "{list}");
    assert_eq!(list["sales"].as_array().map(Vec::len), Some(1), "{list}");
    let (status, elsewhere) = call(&router, Method::GET, ROOT, Value::Null, "book-2").await;
    assert_eq!(status, 200, "{elsewhere}");
    assert_eq!(elsewhere["sales"], json!([]), "{elsewhere}");
    let (status, _) = call(
        &router,
        Method::GET,
        &format!("{ROOT}?number=S-9"),
        Value::Null,
        "book-1",
    )
    .await;
    assert_eq!(status, 404);
}
