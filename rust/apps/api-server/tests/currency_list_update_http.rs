#![forbid(unsafe_code)]
//! A newer list of currencies than the built-in one. The list is chosen once per program, so this file holds one test.

use std::process::Command;
use std::sync::Arc;

use axum::body::Body;
use axum::http::{Method, Request, StatusCode};
use serde_json::{json, Value};
use store::fake::MemoryGraph;
use tower::ServiceExt;
use vimbai_books::configuration::currency_list::take;

async fn call(
    router: &axum::Router,
    method: Method,
    uri: &str,
    body: Value,
) -> (StatusCode, Value) {
    let request = Request::builder()
        .method(method)
        .uri(uri)
        .header("content-type", "application/json")
        .header("x-user-id", "user-1")
        .header("x-book-id", "book-1")
        .body(Body::from(body.to_string()))
        .expect("a request");
    let response = router.clone().oneshot(request).await.expect("an answer");
    let status = response.status();
    let bytes = axum::body::to_bytes(response.into_body(), 5_000_000)
        .await
        .expect("a body");
    (
        status,
        serde_json::from_slice(&bytes).unwrap_or(Value::Null),
    )
}

fn tool(said: &[&str]) -> (bool, String) {
    let done = Command::new(env!("CARGO_BIN_EXE_currency-list"))
        .args(said)
        .output()
        .expect("the tool runs");
    let text = if done.status.success() {
        done.stdout
    } else {
        done.stderr
    };
    (
        done.status.success(),
        String::from_utf8(text).expect("text"),
    )
}

#[tokio::test]
async fn new_money_is_taken_from_a_file_and_a_bad_file_changes_nothing() {
    let folder = std::env::temp_dir().join(format!("vimbai-currency-list-{}", std::process::id()));
    std::fs::create_dir_all(&folder).expect("a folder");
    let file = folder.join("list.json");
    let path = file.to_str().expect("a path");
    let put = |text: &str| std::fs::write(&file, text).expect("written");

    // written by the tool, and edited by a person
    let (done, text) = tool(&["export", "1"]);
    assert!(done, "{text}");
    let mut list: Value = serde_json::from_str(&text).expect("a list");
    let new = json!({"identity": "iso4217/QQQ", "edition": 1, "code": "QQQ", "number": null, "name": "New money",
                     "class": "official", "divided": {"places": 3}, "used": {"first": "2026-01-01", "last": null},
                     "source": "a test"});
    list["register"]["currencies"]
        .as_array_mut()
        .expect("currencies")
        .push(new);
    put(&list.to_string());

    // not sealed: refused, and nothing is put into use
    let (done, why) = tool(&["check", path]);
    assert!(!done && why.contains("sealed"), "{why}");
    assert!(take(file.as_os_str()).is_err());
    assert!(take(folder.join("missing.json").as_os_str()).is_err());

    let (done, sealed) = tool(&["seal", path]);
    assert!(done, "{sealed}");
    put(&sealed);
    let (done, said) = tool(&["check", path]);
    assert!(done && said.contains("added: iso4217/QQQ"), "{said}");
    let said = take(file.as_os_str()).expect("taken");
    assert_eq!(
        said,
        "list of currencies number 1 in use: 1 added, 0 revised"
    );
    std::fs::remove_dir_all(&folder).expect("removed");

    let router = vimbai_api::records::router(Arc::new(MemoryGraph::new()));
    let (status, about) = call(&router, Method::GET, "/currencies/register", json!({})).await;
    assert_eq!(status, StatusCode::OK, "{about}");
    assert_eq!(about["number"], json!(1));
    let missing = about["without_sign"].as_array().expect("codes");
    assert!(missing.contains(&json!("QQQ")), "{about}");

    // the new money keeps its three places, and what was known is as it was
    let (status, held) = call(&router, Method::POST, "/currencies", json!({"code": "QQQ"})).await;
    assert_eq!(status, StatusCode::OK, "{held}");
    assert_eq!(held["decimal_places"], json!(3));
    let book = json!({"name": "The Shop", "tier": "business", "currency": "QQQ"});
    let (status, opened) = call(&router, Method::POST, "/books", book).await;
    assert_eq!(status, StatusCode::OK, "{opened}");
    let (_, all) = call(&router, Method::GET, "/currencies/catalogue", json!({})).await;
    let rows = all["currencies"].as_array().expect("rows");
    assert!(rows
        .iter()
        .any(|row| row["code"] == "USD" && row["decimal_places"] == 2));
}
