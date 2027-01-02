#![forbid(unsafe_code)]
//! The places a Book is in, over HTTP: name them, ask about a day, end one.

use std::sync::Arc;

use axum::body::Body;
use axum::http::{Method, Request, StatusCode};
use serde_json::{json, Value};
use store::fake::MemoryGraph;
use tower::ServiceExt;

const ROOT: &str = "/accounting/jurisdiction";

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

fn names(answer: &Value) -> Vec<String> {
    answer["places"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|one| {
            format!(
                "{} {}",
                one["reason"].as_str().unwrap_or("-"),
                one["name"].as_str().unwrap_or("-")
            )
        })
        .collect()
}

#[tokio::test]
async fn a_business_says_where_it_is_and_asks_about_a_day() {
    let router = vimbai_api::records::router(Arc::new(MemoryGraph::new()));
    let ask = |path: String| {
        let router = router.clone();
        async move { call(&router, Method::GET, &path, Value::Null, "book-1").await }
    };
    let send = |path: String, body: Value| {
        let router = router.clone();
        async move { call(&router, Method::POST, &path, body, "book-1").await }
    };

    // nothing is taken for granted
    let (status, answer) = ask(ROOT.into()).await;
    assert_eq!((status, &answer["places"]), (200, &json!([])), "{answer}");

    let (status, answer) = send(
        ROOT.into(),
        json!({"reason": "incorporation", "code": "RH", "until": "1980-04-18"}),
    )
    .await;
    assert_eq!(status, 200, "{answer}");
    let (status, zimbabwe) = send(
        ROOT.into(),
        json!({"reason": "incorporation", "code": "zw", "from": "1980-04-18"}),
    )
    .await;
    assert_eq!(status, 200, "{zimbabwe}");
    let (status, answer) = send(ROOT.into(), json!({"reason": "operations", "code": "ZA"})).await;
    assert_eq!(status, 200, "{answer}");

    let (status, answer) = ask(format!("{ROOT}?date=1979-06-01")).await;
    assert_eq!(status, 200, "{answer}");
    assert_eq!(
        names(&answer),
        ["incorporation Southern Rhodesia", "operations South Africa"]
    );
    let (_, answer) = ask(format!("{ROOT}?date=2026-12-28")).await;
    assert_eq!(
        names(&answer),
        ["incorporation Zimbabwe", "operations South Africa"]
    );
    assert_eq!(answer["taxes_in_force"], json!([]), "{answer}");

    // letters that meant no place on the day are refused, with what they meant
    let (status, answer) = send(
        ROOT.into(),
        json!({"reason": "data_location", "code": "ZW", "until": "1979-01-01"}),
    )
    .await;
    assert_eq!(status, 422, "{answer}");

    // the Book stops working in South Africa
    let operations = answer_id(&ask(format!("{ROOT}?reason=operations")).await.1);
    let (status, answer) = send(
        format!("{ROOT}/{operations}/end"),
        json!({"on": "2027-01-01"}),
    )
    .await;
    assert_eq!(status, 200, "{answer}");
    let (_, answer) = ask(format!("{ROOT}?date=2027-01-01")).await;
    assert_eq!(names(&answer), ["incorporation Zimbabwe"]);

    // and Zimbabwe was named by mistake
    let id = zimbabwe["id"].as_str().expect("an id").to_owned();
    let (status, _) = call(
        &router,
        Method::DELETE,
        &format!("{ROOT}/{id}"),
        Value::Null,
        "book-1",
    )
    .await;
    assert_eq!(status, 200);
    let (_, answer) = ask(format!("{ROOT}?date=2026-12-28")).await;
    assert_eq!(names(&answer), ["operations South Africa"]);

    // another Book sees none of it
    let (_, answer) = call(&router, Method::GET, ROOT, Value::Null, "book-2").await;
    assert_eq!(answer["places"], json!([]));

    let (status, answer) = ask("/accounting/jurisdictions?date=1975-01-01".into()).await;
    assert_eq!(status, 200, "{answer}");
    let listed: Vec<&str> = answer["places"]
        .as_array()
        .expect("places")
        .iter()
        .filter_map(|one| one["name"].as_str())
        .collect();
    assert!(listed.contains(&"Southern Rhodesia") && !listed.contains(&"Zimbabwe"));
}

fn answer_id(answer: &Value) -> String {
    answer["places"][0]["id"]
        .as_str()
        .expect("an id")
        .to_owned()
}
