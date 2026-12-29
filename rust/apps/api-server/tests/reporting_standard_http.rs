#![forbid(unsafe_code)]
//! The accounting standard a Book reports under, over HTTP, and the edition its reports name.

use std::sync::Arc;

use axum::body::Body;
use axum::http::{Method, Request, StatusCode};
use serde_json::{json, Value};
use store::fake::MemoryGraph;
use tower::ServiceExt;

const ROOT: &str = "/accounting/reporting-standard";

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
async fn a_book_names_its_standard_and_its_reports_carry_the_edition_of_their_year() {
    let router = vimbai_api::records::router(Arc::new(MemoryGraph::new()));
    let (status, none) = call(
        &router,
        Method::GET,
        "/accounting/balance-sheet?as_of_date=2026-06-30",
        Value::Null,
        "book-1",
    )
    .await;
    assert_eq!(status, 200, "{none}");
    assert_eq!(none["prepared_under"]["stated"], json!(false), "{none}");
    let (status, refused) = call(
        &router,
        Method::POST,
        ROOT,
        json!({"standard": "IFRS"}),
        "book-1",
    )
    .await;
    assert_eq!(status, 422, "{refused}");
    let (status, stated) = call(
        &router,
        Method::POST,
        ROOT,
        json!({"standard": "ifrs/ifrs-for-smes", "from": "2020-01-01"}),
        "book-1",
    )
    .await;
    assert_eq!(status, 200, "{stated}");
    let (status, sheet) = call(
        &router,
        Method::GET,
        "/accounting/balance-sheet?as_of_date=2026-06-30",
        Value::Null,
        "book-1",
    )
    .await;
    assert_eq!(status, 200, "{sheet}");
    assert_eq!(sheet["prepared_under"]["edition"], json!("2015"), "{sheet}");
    let (status, profit) = call(
        &router,
        Method::GET,
        "/accounting/income-statement?start_date=2027-01-01&end_date=2027-03-31",
        Value::Null,
        "book-1",
    )
    .await;
    assert_eq!(status, 200, "{profit}");
    assert_eq!(
        profit["prepared_under"]["edition"],
        json!("2025"),
        "{profit}"
    );
    let (status, choices) = call(&router, Method::GET, ROOT, Value::Null, "book-1").await;
    assert_eq!(status, 200, "{choices}");
    assert_eq!(
        choices["standards"][0]["standard"],
        json!("ifrs/ifrs-for-smes")
    );
    let (status, elsewhere) = call(&router, Method::GET, ROOT, Value::Null, "book-2").await;
    assert_eq!(status, 200, "{elsewhere}");
    assert_eq!(elsewhere["stated"], json!(false));
}
