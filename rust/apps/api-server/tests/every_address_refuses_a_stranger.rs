#![forbid(unsafe_code)]
//! P20's first proof: a person without permission is refused at every address.
//!
//! Every address the engine publishes (`docs/routes-snapshot.json`) is called by a stranger: a signed-up person who is not a
//! member of the Book the request names. An address that holds records must refuse, whatever its method, and never answer
//! with the Book's data. Calculators, which hold no records, are found by asking the router that has nothing but them, and
//! the addresses that answer before a Book is known (health, identity, the Books list) are left to their own tests.
//!
//! On 2027-01-02 the stranger was refused 1,006 times by the tenancy gate (403), 294 times by an address that is not served
//! here or hides itself from a non-member (404), and 12 times by the zero-trust service, whose signing key a test machine
//! does not have (503). None answered.
use std::collections::BTreeMap;
use std::sync::Arc;

use axum::body::Body;
use axum::http::{Method, Request, StatusCode};
use serde_json::{json, Value};
use store::fake::MemoryGraph;
use tower::ServiceExt;

const BOOK_LESS: [&str; 4] = ["/health", "/books", "/identity", "/ws"];

async fn call(
    router: &axum::Router,
    method: Method,
    path: &str,
    user: Option<&str>,
    book: Option<&str>,
    body: Value,
) -> (StatusCode, Value) {
    let mut builder = Request::builder()
        .method(method)
        .uri(path)
        .header("content-type", "application/json");
    if let Some(user) = user {
        builder = builder.header("x-user-id", user);
    }
    if let Some(book) = book {
        builder = builder.header("x-book-id", book);
    }
    let response = router
        .clone()
        .oneshot(builder.body(Body::from(body.to_string())).unwrap())
        .await
        .unwrap();
    let status = response.status();
    let bytes = axum::body::to_bytes(response.into_body(), 4_000_000)
        .await
        .unwrap();
    (
        status,
        serde_json::from_slice(&bytes).unwrap_or(Value::Null),
    )
}

async fn person(router: &axum::Router, name: &str) -> String {
    let (status, made) = call(
        router,
        Method::POST,
        "/identity/users/register",
        None,
        None,
        json!({"email": format!("{name}@example.com"), "password": "Str0ng-pass-9", "first_name": name}),
    )
    .await;
    assert!(status.is_success(), "{name} signs up: {made}");
    made["id"].as_str().expect("an id").to_owned()
}

/// Every published address as (method, path), with each path parameter filled in.
fn addresses() -> Vec<(Method, String)> {
    let snapshot =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../docs/routes-snapshot.json");
    let text = std::fs::read_to_string(&snapshot).expect("the routes snapshot");
    let published: Value = serde_json::from_str(&text).expect("the snapshot is JSON");
    let mut found = Vec::new();
    for service in published["services"].as_array().expect("services") {
        for endpoint in service["endpoints"].as_array().expect("endpoints") {
            let endpoint = endpoint.as_str().expect("an endpoint");
            let (method, path) = endpoint.split_once(' ').expect("a method and a path");
            let method = Method::from_bytes(method.as_bytes()).expect("a method");
            found.push((method, path.replace("{}", "probe")));
        }
    }
    found
}

#[tokio::test]
async fn a_stranger_is_refused_at_every_address_that_holds_a_books_records() {
    let graph = Arc::new(MemoryGraph::new());
    let router = vimbai_api::routed(Some(graph));
    let calculators = vimbai_api::routed(None);

    let owner = person(&router, "owner").await;
    let (status, opened) = call(
        &router,
        Method::POST,
        "/books",
        Some(&owner),
        None,
        json!({"name": "The Owner's Trade", "currency": "USD", "tier": "business"}),
    )
    .await;
    assert!(status.is_success(), "the owner opens a Book: {opened}");
    let book = opened["book"]["id"].as_str().expect("a Book").to_owned();
    let stranger = person(&router, "stranger").await;

    let all = addresses();
    assert!(
        all.len() > 1000,
        "only {} addresses were read from the snapshot",
        all.len()
    );
    let mut answered: Vec<String> = Vec::new();
    let mut statuses: BTreeMap<u16, usize> = BTreeMap::new();
    let mut calculators_skipped = 0;
    for (method, path) in all {
        if BOOK_LESS.iter().any(|open| path.starts_with(open)) {
            continue;
        }
        let (calculated, _) =
            call(&calculators, method.clone(), &path, None, None, json!({})).await;
        if calculated != StatusCode::NOT_FOUND && calculated != StatusCode::METHOD_NOT_ALLOWED {
            calculators_skipped += 1;
            continue;
        }
        let (status, body) = call(
            &router,
            method.clone(),
            &path,
            Some(&stranger),
            Some(&book),
            json!({}),
        )
        .await;
        *statuses.entry(status.as_u16()).or_default() += 1;
        if status.is_success() {
            answered.push(format!(
                "{method} {path} answered {status}: {}",
                body.to_string().chars().take(160).collect::<String>()
            ));
        }
    }
    assert!(
        answered.is_empty(),
        "{} addresses answered a stranger (statuses {statuses:?}, {calculators_skipped} calculators skipped):\n{}",
        answered.len(),
        answered.join("\n")
    );
    assert!(
        statuses.values().sum::<usize>() > 900,
        "too few record addresses were tried: {statuses:?}"
    );
}

/// The last words of an address a reader may ask by POST, as the gate lists them, and the addresses about the caller.
const READS_BY_POST: [&str; 21] = [
    "query",
    "search",
    "find",
    "analyze",
    "analyse",
    "analysis",
    "variance-analysis",
    "quick-analysis",
    "compare",
    "comparison",
    "decision",
    "calculate",
    "quote",
    "convert",
    "batch-convert",
    "preview",
    "simulate",
    "what-if",
    "estimate",
    "validate",
    "verify",
];

#[tokio::test]
async fn a_viewer_reads_the_book_and_changes_nothing_in_it() {
    let graph = Arc::new(MemoryGraph::new());
    let router = vimbai_api::routed(Some(graph));
    let calculators = vimbai_api::routed(None);
    let owner = person(&router, "owner").await;
    let (_, opened) = call(
        &router,
        Method::POST,
        "/books",
        Some(&owner),
        None,
        json!({"name": "The Owner's Trade", "currency": "USD", "tier": "business"}),
    )
    .await;
    let book = opened["book"]["id"].as_str().expect("a Book").to_owned();
    let viewer = person(&router, "viewer").await;
    let (status, invited) = call(
        &router,
        Method::POST,
        &format!("/books/{book}/members"),
        Some(&owner),
        Some(&book),
        json!({"user_id": viewer, "role": "viewer", "wrapped_book_key": "a fixture key"}),
    )
    .await;
    assert!(status.is_success(), "{invited}");
    let (status, accepted) = call(
        &router,
        Method::POST,
        &format!("/books/{book}/members/accept"),
        Some(&viewer),
        Some(&book),
        json!({}),
    )
    .await;
    assert!(status.is_success(), "{accepted}");

    // the viewer reads
    let (status, body) = call(
        &router,
        Method::GET,
        "/accounting/accounts",
        Some(&viewer),
        Some(&book),
        Value::Null,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");

    // and at every address that could change the Book, is refused before the handler reads what was sent
    let mut changed: Vec<String> = Vec::new();
    let mut refused = 0;
    for (method, path) in addresses() {
        // the calculators hold nothing; the zero-trust service answers only a signed caller, and refuses everyone else itself
        if method == Method::GET
            || BOOK_LESS.iter().any(|open| path.starts_with(open))
            || ["/mfa-auth", "/calc/", "/zero-trust-data"]
                .iter()
                .any(|own| path.starts_with(own))
        {
            continue;
        }
        let last = path
            .trim_end_matches('/')
            .rsplit('/')
            .next()
            .unwrap_or_default()
            .to_owned();
        if method == Method::POST && READS_BY_POST.contains(&last.as_str()) {
            continue;
        }
        let (calculated, _) =
            call(&calculators, method.clone(), &path, None, None, json!({})).await;
        if calculated != StatusCode::NOT_FOUND && calculated != StatusCode::METHOD_NOT_ALLOWED {
            continue;
        }
        let (status, body) = call(
            &router,
            method.clone(),
            &path,
            Some(&viewer),
            Some(&book),
            json!({}),
        )
        .await;
        match status {
            StatusCode::FORBIDDEN => refused += 1,
            // not served here: the address is published by a service this engine does not answer
            StatusCode::NOT_FOUND if body.is_null() => {}
            other => changed.push(format!(
                "{method} {path} answered {other}: {}",
                body.to_string().chars().take(120).collect::<String>()
            )),
        }
    }
    assert!(
        changed.is_empty(),
        "{} addresses were not refused to a viewer:\n{}",
        changed.len(),
        changed.join("\n")
    );
    assert!(refused > 300, "only {refused} changes were refused");

    // the same change from someone whose role writes goes through to the handler
    let (status, body) = call(
        &router,
        Method::POST,
        "/accounting/accounts",
        Some(&owner),
        Some(&book),
        json!({"account_number": "1099", "name": "Float", "account_type": "asset"}),
    )
    .await;
    assert!(status.is_success(), "{body}");
}
