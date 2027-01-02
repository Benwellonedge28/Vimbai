#![forbid(unsafe_code)]
//! P20's second proof: a stolen or old session is refused.
//!
//! A token's signature says it was minted here, and nothing more. These tests put the engine behind the gateway, the
//! way the on-device runtime and the sync server run it, and check that a token stops opening Books once the session
//! it belongs to has ended, once the password it was issued under has changed, or once its account is switched off; that
//! a token signed with another key, or none at all, opens nothing; and that a client cannot name itself with a header.
use std::sync::{Arc, Once};

use axum::body::Body;
use axum::http::{Method, Request, StatusCode};
use serde_json::{json, Value};
use store::fake::MemoryGraph;
use tower::ServiceExt;
use vimbai_gateway::{addresses, gateway, Gateway};

const SECRET: &str = "a-test-secret-for-the-gateway-session-checks-0123456789";

fn behind_the_gateway() -> axum::Router {
    static KEY: Once = Once::new();
    KEY.call_once(|| std::env::set_var("VIMBAI_JWT_SECRET", SECRET));
    let engine = api::routed(Some(Arc::new(MemoryGraph::new())));
    let gate = Gateway {
        secret: SECRET.to_string(),
        mounts: addresses::mounts(addresses::manifest()),
        unserved: Vec::new(),
        engine: engine.clone(),
    };
    axum::Router::new()
        .fallback_service(engine)
        .layer(axum::middleware::from_fn_with_state(gate, gateway::check))
}

async fn call(
    app: &axum::Router,
    method: Method,
    path: &str,
    token: Option<&str>,
    headers: &[(&str, &str)],
    body: Value,
) -> (StatusCode, Value) {
    let mut builder = Request::builder()
        .method(method)
        .uri(path)
        .header("content-type", "application/json");
    if let Some(token) = token {
        builder = builder.header("authorization", format!("Bearer {token}"));
    }
    for (name, value) in headers {
        builder = builder.header(*name, *value);
    }
    let response = app
        .clone()
        .oneshot(builder.body(Body::from(body.to_string())).unwrap())
        .await
        .unwrap();
    let status = response.status();
    let bytes = axum::body::to_bytes(response.into_body(), 1_000_000)
        .await
        .unwrap();
    (
        status,
        serde_json::from_slice(&bytes).unwrap_or(Value::Null),
    )
}

struct Person {
    id: String,
    token: String,
}

async fn signed_up(app: &axum::Router, name: &str, password: &str) -> Person {
    let (status, made) = call(
        app,
        Method::POST,
        "/identity/users/register",
        None,
        &[],
        json!({"username": name, "email": format!("{name}@example.com"), "first_name": name, "last_name": "Moyo",
               "password": password}),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{made}");
    Person {
        id: made["id"].as_str().unwrap().to_owned(),
        token: signed_in(app, name, password).await,
    }
}

async fn signed_in(app: &axum::Router, name: &str, password: &str) -> String {
    let (status, session) = call(
        app,
        Method::POST,
        "/identity/users/login",
        None,
        &[],
        json!({"username": name, "password": password}),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{session}");
    session["access_token"].as_str().unwrap().to_owned()
}

/// Open a Book as this person and answer its id.
async fn opened_book(app: &axum::Router, token: &str) -> String {
    let (status, opened) = call(
        app,
        Method::POST,
        "/books",
        Some(token),
        &[],
        json!({"name": "Moyo Trading", "currency": "USD", "tier": "business"}),
    )
    .await;
    assert!(status.is_success(), "{opened}");
    opened["book"]["id"].as_str().unwrap().to_owned()
}

/// Whether this token still reads the Book's accounts.
async fn reads(app: &axum::Router, token: &str, book: &str) -> (StatusCode, Value) {
    call(
        app,
        Method::GET,
        "/accounting/accounts",
        Some(token),
        &[("x-book-id", book)],
        Value::Null,
    )
    .await
}

#[tokio::test]
async fn an_ended_session_no_longer_opens_the_book_it_opened_a_moment_ago() {
    let app = behind_the_gateway();
    let owner = signed_up(&app, "tariro", "Correct-Horse-9").await;
    let book = opened_book(&app, &owner.token).await;
    let (status, body) = reads(&app, &owner.token, &book).await;
    assert_eq!(
        status,
        StatusCode::OK,
        "the owner reads their own Book: {body}"
    );

    let (status, listed) = call(
        &app,
        Method::GET,
        "/identity/sessions",
        Some(&owner.token),
        &[],
        Value::Null,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{listed}");
    let session = listed["sessions"][0]["session_id"]
        .as_str()
        .unwrap()
        .to_owned();
    let (status, ended) = call(
        &app,
        Method::DELETE,
        &format!("/identity/sessions/{session}"),
        Some(&owner.token),
        &[],
        Value::Null,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{ended}");

    // a copy of that token, held by anyone, is now only a string
    let (status, body) = reads(&app, &owner.token, &book).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED, "{body}");
    assert_eq!(body["detail"], json!("Session is no longer active"));

    // and signing in again is the way back
    let fresh = signed_in(&app, "tariro", "Correct-Horse-9").await;
    let (status, _) = reads(&app, &fresh, &book).await;
    assert_eq!(status, StatusCode::OK);
}

#[tokio::test]
async fn a_token_issued_before_the_password_changed_is_refused() {
    let app = behind_the_gateway();
    let owner = signed_up(&app, "rudo", "Correct-Horse-9").await;
    let book = opened_book(&app, &owner.token).await;
    let stolen = owner.token.clone();

    let (status, changed) = call(
        &app,
        Method::POST,
        &format!("/identity/users/{}/change-password", owner.id),
        Some(&owner.token),
        &[],
        json!({"current_password": "Correct-Horse-9", "new_password": "Another-Horse-10"}),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{changed}");

    let (status, body) = reads(&app, &stolen, &book).await;
    assert_eq!(
        status,
        StatusCode::UNAUTHORIZED,
        "the token from before the change: {body}"
    );
    let fresh = signed_in(&app, "rudo", "Another-Horse-10").await;
    let (status, body) = reads(&app, &fresh, &book).await;
    assert_eq!(status, StatusCode::OK, "{body}");
}

#[tokio::test]
async fn a_switched_off_account_cannot_ride_the_token_it_holds() {
    let app = behind_the_gateway();
    let owner = signed_up(&app, "chipo", "Correct-Horse-9").await;
    let book = opened_book(&app, &owner.token).await;
    let (status, body) = call(
        &app,
        Method::PUT,
        &format!("/identity/users/{}", owner.id),
        Some(&owner.token),
        &[],
        json!({"is_active": false}),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");

    let (status, body) = reads(&app, &owner.token, &book).await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{body}");
    assert_eq!(body["detail"], json!("Account is not active"));
}

#[tokio::test]
async fn a_forged_token_a_missing_one_and_a_claimed_header_open_nothing() {
    let app = behind_the_gateway();
    let owner = signed_up(&app, "farai", "Correct-Horse-9").await;
    let book = opened_book(&app, &owner.token).await;

    // the same body, signed with a key that is not this machine's
    let mut parts: Vec<&str> = owner.token.split('.').collect();
    parts[2] = "c2lnbmVkLXdpdGgtc29tZWJvZHktZWxzZXMta2V5";
    let forged = parts.join(".");
    let (status, _) = reads(&app, &forged, &book).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);

    // no token at all, but the owner's id written in by the caller
    let (status, _) = call(
        &app,
        Method::GET,
        "/accounting/accounts",
        None,
        &[("x-book-id", &book), ("x-user-id", &owner.id)],
        Value::Null,
    )
    .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);

    // somebody else's valid token with the owner's id written in: the header is replaced by the token's person
    let stranger = signed_up(&app, "nyasha", "Correct-Horse-9").await;
    let (status, _) = call(
        &app,
        Method::GET,
        "/accounting/accounts",
        Some(&stranger.token),
        &[("x-book-id", &book), ("x-user-id", &owner.id)],
        Value::Null,
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN);
}
