#![forbid(unsafe_code)]
//! P20's third proof: a device that was offline sends its work once.
//!
//! A phone keeps what it wrote while it had no signal and sends it when the signal comes back. The ways that goes wrong
//! are the ones a person cannot see: the Book stores the batch but the answer is lost on the way back, so the phone sends
//! it again with the next day's work on top; two of the phone's own sync cycles start at once; another device reuses an
//! entry's id. Each of these must leave every piece of work in the Book exactly once, as it was first written.
use std::collections::BTreeMap;
use std::sync::Arc;

use axum::body::Body;
use axum::http::{Method, Request, StatusCode};
use serde_json::{json, Value};
use store::fake::MemoryGraph;
use tower::ServiceExt;

async fn call(
    router: &axum::Router,
    user: &str,
    method: Method,
    path: &str,
    body: Value,
) -> (StatusCode, Value) {
    let mut request = Request::builder()
        .method(method)
        .uri(path)
        .header("content-type", "application/json")
        .header("x-user-id", user);
    // a call about one Book names it, the way the app does
    if let Some(book) = path
        .strip_prefix("/books/")
        .and_then(|rest| rest.split('/').next())
    {
        request = request.header("x-book-id", book);
    }
    let request = request.body(Body::from(body.to_string())).unwrap();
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

fn entries(ids: &[&str], day: f64) -> Value {
    Value::Array(
        ids.iter()
            .map(|id| json!({"entry_id": id, "payload": format!("cipher-{id}"), "created_at": day}))
            .collect(),
    )
}

async fn device(router: &axum::Router, user: &str, book: &str, name: &str) -> String {
    let (status, made) = call(
        router,
        user,
        Method::POST,
        &format!("/books/{book}/devices"),
        json!({"device_name": name, "now": 1002.0}),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{made}");
    made["device_id"].as_str().expect("a device").to_owned()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 8)]
async fn work_written_offline_reaches_the_book_once_however_often_it_is_sent() {
    let router = vimbai_api::routed(Some(Arc::new(MemoryGraph::new())));
    let owner = "owner-1";
    let (status, made) = call(
        &router,
        owner,
        Method::POST,
        "/books",
        json!({"name": "Market Stall", "tier": "business", "now": 1000.0, "wrapped_book_key": "wrapped-for-owner"}),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{made}");
    let book = made["book"]["id"].as_str().expect("a Book").to_owned();
    let phone = device(&router, owner, &book, "phone").await;
    let push = format!("/books/{book}/entries/push");

    // Monday, no signal: two sales. The signal comes back and they are sent, but the answer never reaches the phone.
    let (status, first) = call(
        &router,
        owner,
        Method::POST,
        &push,
        json!({"device_id": phone, "entries": entries(&["mon-1", "mon-2"], 1100.0)}),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{first}");
    assert_eq!(first["accepted"], json!(2));

    // Tuesday: the phone still holds Monday as unsent, so it sends Monday again with Tuesday's sale on top.
    let (status, again) = call(
        &router,
        owner,
        Method::POST,
        &push,
        json!({"device_id": phone, "entries": entries(&["mon-1", "mon-2", "tue-1"], 1200.0)}),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{again}");
    assert_eq!(again["accepted"], json!(1), "only Tuesday is new: {again}");
    // and the phone gets the Book's receipt for all three, so it stops holding Monday as unsent
    let receipted: Vec<&str> = again["receipts"]
        .as_array()
        .expect("receipts")
        .iter()
        .map(|one| {
            assert_eq!(one["standing"], json!("committed"), "{one}");
            assert_eq!(one["posted"], json!(true), "{one}");
            one["entry_id"].as_str().unwrap_or_default()
        })
        .collect();
    assert_eq!(receipted, ["mon-1", "mon-2", "tue-1"], "{again}");

    // Wednesday: two sync cycles start at the same moment and send the same batch.
    let mut racing = Vec::new();
    for _ in 0..8 {
        let router = router.clone();
        let push = push.clone();
        let body = json!({"device_id": phone, "entries": entries(&["wed-1"], 1300.0)});
        racing.push(tokio::spawn(async move {
            call(&router, owner, Method::POST, &push, body).await
        }));
    }
    let mut accepted = 0;
    for cycle in racing {
        let (status, answer) = cycle.await.expect("a cycle");
        assert_eq!(status, StatusCode::OK, "{answer}");
        accepted += answer["accepted"].as_i64().unwrap_or_default();
    }
    assert_eq!(
        accepted, 1,
        "Wednesday's sale is stored by one of the eight cycles"
    );

    // A second device reuses Monday's id with different content: it does not replace what the phone wrote.
    let tablet = device(&router, owner, &book, "tablet").await;
    let (status, reused) = call(
        &router,
        owner,
        Method::POST,
        &push,
        json!({"device_id": tablet, "entries": [{"entry_id": "mon-1", "payload": "something-else", "created_at": 1400.0}]}),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{reused}");
    assert_eq!(reused["accepted"], json!(0), "{reused}");
    assert_eq!(
        reused["already_stored"],
        json!(0),
        "another intent under the same id is not a retry: {reused}"
    );
    assert_eq!(
        reused["conflicts"][0]["entry_id"],
        json!("mon-1"),
        "{reused}"
    );
    assert_eq!(
        reused["conflicts"][0]["failed"],
        json!(["identity"]),
        "{reused}"
    );

    // What the Book holds: each piece of work once, as the phone first wrote it, in the order it arrived.
    let (status, pulled) = call(
        &router,
        owner,
        Method::GET,
        &format!("/books/{book}/entries?since=0&limit=500"),
        Value::Null,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{pulled}");
    let mut held: BTreeMap<String, (String, i64)> = BTreeMap::new();
    for entry in pulled["entries"].as_array().expect("entries") {
        let id = entry["entry_id"].as_str().expect("an id").to_owned();
        let kept = (
            entry["payload"].as_str().unwrap_or_default().to_owned(),
            entry["seq"].as_i64().unwrap_or_default(),
        );
        assert!(
            held.insert(id.clone(), kept).is_none(),
            "{id} is in the Book twice: {pulled}"
        );
    }
    let ids: Vec<&str> = held.keys().map(String::as_str).collect();
    assert_eq!(ids, ["mon-1", "mon-2", "tue-1", "wed-1"], "{pulled}");
    assert_eq!(held["mon-1"].0, "cipher-mon-1", "the first writing stands");
    assert!(held["mon-1"].1 < held["tue-1"].1 && held["tue-1"].1 < held["wed-1"].1);
    assert_eq!(
        pulled["book_seq"],
        json!(4),
        "the sequence rose once for each piece of work stored, and never for a repeat"
    );
}
