#![forbid(unsafe_code)]
//! Stock that is bought in one unit and sold in another, over HTTP.

use std::sync::Arc;

use axum::body::Body;
use axum::http::{Method, Request, StatusCode};
use serde_json::{json, Value};
use store::fake::MemoryGraph;
use tower::ServiceExt;

async fn call(
    router: &axum::Router,
    book: &str,
    ask: (Method, &str),
    body: Value,
) -> (StatusCode, Value) {
    let request = Request::builder()
        .method(ask.0)
        .uri(ask.1)
        .header("content-type", "application/json")
        .header("x-user-id", "user-1")
        .header("x-book-id", book)
        .body(Body::from(body.to_string()))
        .unwrap();
    let response = router.clone().oneshot(request).await.unwrap();
    let status = response.status();
    let bytes = axum::body::to_bytes(response.into_body(), 4_000_000)
        .await
        .unwrap();
    (
        status,
        serde_json::from_slice(&bytes).unwrap_or(Value::Null),
    )
}

#[tokio::test]
async fn bought_by_the_drum_and_sold_by_the_bottle_and_by_weight() {
    let router = vimbai_api::records::router(Arc::new(MemoryGraph::new()));
    let post = |path: &'static str, body: Value| {
        let router = router.clone();
        async move { call(&router, "book-1", (Method::POST, path), body).await }
    };
    let oil = json!({
        "code": "OIL", "name": "Cooking oil", "unit": "L",
        "packages": [{"name": "drum", "holds": "200", "of": "L"}, {"name": "bottle", "holds": "750", "of": "mL"}],
        "relation": {"quantity": "0.92", "unit": "kg/L", "source": "the supplier"},
    });
    let (status, added) = post("/inventory/items", oil).await;
    assert_eq!(status, StatusCode::OK, "{added}");
    let path = "/inventory/items/OIL/movements";
    for body in [
        json!({"what": "received", "quantity": "2", "unit": "drums", "reference": "GRN-7"}),
        json!({"what": "sold", "quantity": 4, "unit": "bottle"}),
        json!({"what": "sold", "quantity": "46", "unit": "kg"}),
    ] {
        let (status, answer) = post(path, body).await;
        assert_eq!(status, StatusCode::OK, "{answer}");
    }
    let ask = |method, path| call(&router, "book-1", (method, path), Value::Null);
    // 400 L, less 3 L, less the 50 L that weigh 46 kg
    let (_, item) = ask(Method::GET, "/inventory/items/OIL?unit=bottle").await;
    assert_eq!(
        item["on_hand"],
        json!({"quantity": "347", "unit": "L", "exact": true})
    );
    assert_eq!(
        item["on_hand_in"],
        json!({"quantity": "462.666667", "unit": "bottle", "exact": false})
    );

    let (status, refused) =
        post(path, json!({"what": "sold", "quantity": 2, "unit": "drum"})).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{refused}");

    let (_, all) = ask(Method::GET, path).await;
    assert_eq!(all["movements"].as_array().map(Vec::len), Some(3));
    let id = all["movements"][0]["id"].as_str().expect("an id");
    let (status, back) = ask_back(&router, id).await;
    assert_eq!(status, StatusCode::OK, "{back}");
    assert_eq!(back["item"]["on_hand"]["quantity"], json!("397"));

    let (status, _) = call(&router, "book-2", (Method::GET, path), Value::Null).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    let (_, units) = ask(Method::GET, "/inventory/units?search=kg").await;
    assert_eq!(units["units"][0]["name"], json!("kilogram"));
    let smaller = json!({"name": "drum", "holds": "180", "of": "L"});
    let (status, item) = call(
        &router,
        "book-1",
        (Method::PUT, "/inventory/items/OIL/packages"),
        smaller,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{item}");
    let (_, items) = ask(Method::GET, "/inventory/items").await;
    assert_eq!(items["items"], json!([item]));
}

async fn ask_back(router: &axum::Router, id: &str) -> (StatusCode, Value) {
    let path = format!("/inventory/items/OIL/movements/{id}/take-back");
    call(
        router,
        "book-1",
        (Method::POST, &path),
        json!({"note": "wrong customer"}),
    )
    .await
}
