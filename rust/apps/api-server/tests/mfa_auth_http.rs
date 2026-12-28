#![forbid(unsafe_code)]
//! mfa-auth-service answers at the addresses it published, from the identity crate.
//!
//! The service published /setup, /verify and /challenge under its own prefix, so a client keeps calling what it was
//! told. What it answers is the person's second factor: enrolling themselves, verifying their own code, and raising a
//! five-minute challenge they alone can spend.

use std::sync::Arc;

use axum::body::Body;
use axum::http::{Method, Request, StatusCode};
use serde_json::{json, Value};
use store::fake::MemoryGraph;
use tower::ServiceExt;

const CALLER: &str = "user-mfa";

/// The code the caller's authenticator app is showing now.
fn shown(secret: &Value) -> String {
    let now = common::clock::unix_seconds().unwrap();
    mfa::totp::code_at(secret.as_str().unwrap(), now).unwrap()
}

/// Six digits the app is not showing, now or a minute either side.
fn wrong_code(secret: &Value) -> String {
    let now = common::clock::unix_seconds().unwrap();
    (0..10)
        .map(|digit| format!("{digit:06}"))
        .find(|code| mfa::totp::verify_at(secret.as_str().unwrap(), code, now, 3).is_none())
        .unwrap()
}

fn router() -> axum::Router {
    vimbai_api::records::router(Arc::new(MemoryGraph::new()))
}

async fn call(
    app: &axum::Router,
    method: Method,
    uri: &str,
    payload: Value,
) -> (StatusCode, Value) {
    let request = Request::builder()
        .method(method)
        .uri(uri)
        .header("content-type", "application/json")
        .header("x-user-id", CALLER)
        .header("x-book-id", "book-mfa");
    let response = app
        .clone()
        .oneshot(request.body(Body::from(payload.to_string())).unwrap())
        .await
        .unwrap();
    let status = response.status();
    let bytes = axum::body::to_bytes(response.into_body(), 2_000_000)
        .await
        .unwrap();
    (
        status,
        serde_json::from_slice(&bytes).unwrap_or(Value::Null),
    )
}

#[tokio::test]
async fn enrolling_answers_the_secret_and_eight_backup_codes() {
    let app = router();
    let (status, answer) = call(
        &app,
        Method::POST,
        "/mfa-auth/setup",
        json!({"user_id": CALLER, "method": "totp"}),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{answer}");
    assert_eq!(answer["user_id"], CALLER);
    assert!(answer["secret"].as_str().unwrap().len() >= 16, "{answer}");
    assert_eq!(answer["backup_codes"].as_array().unwrap().len(), 8);
    assert!(
        answer["qr_uri"]
            .as_str()
            .unwrap()
            .starts_with("otpauth://totp/Vimbai:user-mfa?secret="),
        "{answer}"
    );

    // one enrolment per person: enrolling again replaces it rather than holding two
    let (status, again) = call(
        &app,
        Method::POST,
        "/mfa-auth/setup",
        json!({"user_id": CALLER}),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{again}");
    let (status, health) = call(&app, Method::GET, "/mfa-auth/status", json!(null)).await;
    assert_eq!(status, StatusCode::OK, "{health}");
    assert_eq!(health["enrolled_users"], 1, "{health}");
    assert_ne!(
        answer["secret"], again["secret"],
        "a re-enrolment kept the old secret"
    );
}

#[tokio::test]
async fn verifying_before_enrolling_says_so_rather_than_rejecting_a_code() {
    let app = router();
    let (status, answer) = call(
        &app,
        Method::POST,
        "/mfa-auth/verify",
        json!({"user_id": CALLER, "code": "123456"}),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{answer}");
    assert_eq!(answer["verified"], false, "{answer}");
    assert_eq!(
        answer["message"], "MFA not set up for this user",
        "{answer}"
    );

    let (_, enrolled) = call(
        &app,
        Method::POST,
        "/mfa-auth/setup",
        json!({"user_id": CALLER}),
    )
    .await;

    // any six digits used to do; now they have to be the ones on the person's phone
    let (status, wrong) = call(
        &app,
        Method::POST,
        "/mfa-auth/verify",
        json!({"user_id": CALLER, "code": wrong_code(&enrolled["secret"])}),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{wrong}");
    assert_eq!(wrong["verified"], false, "{wrong}");

    let right = json!({"user_id": CALLER, "code": shown(&enrolled["secret"])});
    let (status, good) = call(&app, Method::POST, "/mfa-auth/verify", right.clone()).await;
    assert_eq!(status, StatusCode::OK, "{good}");
    assert_eq!(good["verified"], true, "{good}");
    assert_eq!(good["access_token"].as_str().unwrap().len(), 64, "{good}");

    let (_, again) = call(&app, Method::POST, "/mfa-auth/verify", right).await;
    assert_eq!(again["verified"], false, "a code worked twice: {again}");

    let (_, short) = call(
        &app,
        Method::POST,
        "/mfa-auth/verify",
        json!({"user_id": CALLER, "code": "12345"}),
    )
    .await;
    assert_eq!(short["verified"], false, "{short}");
    assert_eq!(short["message"], "Invalid MFA code", "{short}");
}

#[tokio::test]
async fn nobody_enrols_a_second_factor_for_someone_else() {
    let app = router();
    let (status, refused) = call(
        &app,
        Method::POST,
        "/mfa-auth/setup",
        json!({"user_id": "someone-else"}),
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{refused}");
}

#[tokio::test]
async fn a_challenge_is_raised_for_the_caller_and_spent_once() {
    let app = router();
    let (_, enrolled) = call(&app, Method::POST, "/mfa-auth/setup", json!({})).await;
    let (status, raised) = call(
        &app,
        Method::POST,
        "/mfa-auth/challenge",
        json!({"user_id": CALLER}),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{raised}");
    assert_eq!(raised["expires_in_minutes"], 5, "{raised}");
    assert_eq!(raised["method"], "totp", "{raised}");
    let id = raised["challenge_id"].as_str().unwrap().to_string();

    // a wrong code answers no and leaves the challenge in place, as shipped
    let (status, wrong) = call(
        &app,
        Method::POST,
        &format!("/mfa-auth/challenge/{id}/verify"),
        json!({"code": wrong_code(&enrolled["secret"])}),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{wrong}");
    assert_eq!(wrong["verified"], false, "{wrong}");

    let right = json!({"code": shown(&enrolled["secret"])});
    let address = format!("/mfa-auth/challenge/{id}/verify");
    let (status, spent) = call(&app, Method::POST, &address, right.clone()).await;
    assert_eq!(status, StatusCode::OK, "{spent}");
    assert_eq!(spent["verified"], true, "{spent}");
    let (status, gone) = call(&app, Method::POST, &address, right).await;
    assert_eq!(status, StatusCode::NOT_FOUND, "{gone}");

    // an unknown challenge is missing rather than refused
    let (status, missing) = call(
        &app,
        Method::POST,
        "/mfa-auth/challenge/not-a-challenge/verify",
        json!({"code": "000000"}),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND, "{missing}");
}

#[tokio::test]
async fn a_caller_cannot_name_the_moment_a_code_is_checked_at() {
    let app = router();
    let (_, enrolled) = call(&app, Method::POST, "/mfa-auth/setup", json!({})).await;
    // the code the app showed at nine that morning, sent with that moment. Expiry itself is pinned beside the rule
    let then = 1_794_646_800;
    let old = mfa::totp::code_at(enrolled["secret"].as_str().unwrap(), then).unwrap();
    let now = common::clock::unix_seconds().unwrap();
    if mfa::totp::verify_at(enrolled["secret"].as_str().unwrap(), &old, now, 3).is_some() {
        return; // one draw in a hundred thousand: the old code happens to be showing again
    }
    let (status, late) = call(
        &app,
        Method::POST,
        "/mfa-auth/verify",
        json!({"code": old, "now": "2026-11-14T09:00:00Z"}),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{late}");
    assert_eq!(late["verified"], false, "{late}");
}
