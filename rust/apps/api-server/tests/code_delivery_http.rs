#![forbid(unsafe_code)]
//! A code for a second factor, or for a new password, goes to the person by the method chosen and stays out of the records.
//!
//! These run in one test because the gateway is named by the settings of the process.

use std::io::{Read, Write};
use std::net::TcpListener;
use std::sync::mpsc::{channel, Receiver};
use std::sync::Arc;
use std::time::Duration;

use axum::body::Body;
use axum::http::{Method, Request, StatusCode};
use serde_json::{json, Value};
use store::fake::MemoryGraph;
use tower::ServiceExt;
use vimbai_api::code_delivery::{GATEWAY_SECRET, GATEWAY_URL, SIGNATURE};

const PASSWORD: &str = "correct horse battery";

async fn call(
    graph: &Arc<MemoryGraph>,
    method: Method,
    path: &str,
    body: Value,
    token: &str,
) -> (StatusCode, Value) {
    let request = Request::builder()
        .method(method)
        .uri(format!("/identity{path}"))
        .header("content-type", "application/json")
        .header("authorization", format!("Bearer {token}"))
        .body(Body::from(body.to_string()))
        .unwrap();
    let response = vimbai_api::records::router(graph.clone())
        .oneshot(request)
        .await
        .unwrap();
    let status = response.status();
    let bytes = axum::body::to_bytes(response.into_body(), 500_000)
        .await
        .unwrap();
    (
        status,
        serde_json::from_slice(&bytes).unwrap_or(Value::Null),
    )
}

/// A gateway that accepts every message and passes on what it was given.
fn gateway() -> (String, Receiver<Value>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = format!("http://{}/messages", listener.local_addr().unwrap());
    let (told, hears) = channel();
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let mut stream = stream.unwrap();
            let mut text = String::new();
            let mut part = [0u8; 4096];
            // one message is whole when its closing brace has come
            while !text.ends_with('}') {
                let read = stream.read(&mut part).unwrap();
                text.push_str(std::str::from_utf8(&part[..read]).unwrap());
            }
            assert!(text.contains(SIGNATURE), "{text}");
            let body = text.split("\r\n\r\n").nth(1).unwrap();
            told.send(serde_json::from_str(body).unwrap()).unwrap();
            stream.write_all(b"HTTP/1.1 202 Accepted\r\n\r\n").unwrap();
        }
    });
    (address, hears)
}

async fn login(graph: &Arc<MemoryGraph>) -> (StatusCode, Value) {
    let who = json!({"username": "rudo", "password": PASSWORD});
    call(graph, Method::POST, "/users/login", who, "").await
}

#[tokio::test(flavor = "multi_thread")]
async fn a_code_goes_to_the_person_and_to_nobody_else() {
    let graph = Arc::new(MemoryGraph::new());
    let (status, body) = call(
        &graph,
        Method::POST,
        "/users/register",
        json!({"email": "rudo@example.com", "username": "rudo", "first_name": "Rudo", "last_name": "Dube",
               "role_ids": ["admin"], "phone": "+263771234567", "password": PASSWORD}),
        "",
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{body}");
    let session = login(&graph).await.1;
    let token = session["access_token"].as_str().unwrap().to_string();
    let me = call(&graph, Method::GET, "/users/me", json!({}), &token)
        .await
        .1;
    let id = me["id"].as_str().unwrap().to_string();
    let setup = format!("/users/{id}/mfa/setup");
    let verify = format!("/users/{id}/mfa/verify");
    let disable = format!("/users/{id}/mfa/disable");
    let sms = json!({"method": "sms"});

    // without a gateway nobody is told that a code was sent
    let (status, body) = call(&graph, Method::POST, &setup, sms.clone(), &token).await;
    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE, "{body}");

    let (address, hears) = gateway();
    let next = || {
        hears
            .recv_timeout(Duration::from_secs(10))
            .expect("a message at the gateway")
    };
    std::env::set_var(GATEWAY_URL, &address);
    std::env::set_var(GATEWAY_SECRET, "between us");

    // the code is in the message alone
    let (status, body) = call(&graph, Method::POST, &setup, sms.clone(), &token).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let message = next();
    assert_eq!(message["channel"], json!("sms"));
    assert_eq!(message["to"], json!("+263771234567"));
    let first = message["code"].as_str().unwrap().to_string();
    assert_eq!(first.len(), 6);
    assert!(!body.to_string().contains(&first), "{body}");
    let (_, trail) = call(&graph, Method::GET, "/audit-logs", json!({}), &token).await;
    assert!(trail.to_string().contains("mfa.setup"), "{trail}");
    assert!(
        !trail.to_string().contains(&format!("\"{first}\"")),
        "{trail}"
    );

    // a newer code takes the place of the older one
    call(&graph, Method::POST, &setup, sms.clone(), &token).await;
    let second = next()["code"].clone();
    if second != json!(first) {
        let (status, _) = call(
            &graph,
            Method::POST,
            &verify,
            json!({"code": first}),
            &token,
        )
        .await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
    }
    let (status, body) = call(
        &graph,
        Method::POST,
        &verify,
        json!({"code": second}),
        &token,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["recovery_codes"].as_array().map(Vec::len), Some(10));
    let recovery = body["recovery_codes"][0].clone();

    // a session alone neither replaces the factor nor moves its codes to another phone
    let (status, _) = call(
        &graph,
        Method::POST,
        &setup,
        json!({"method": "totp"}),
        &token,
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT);
    let moved = json!({"phone": "+10000000000"});
    call(&graph, Method::PUT, &format!("/users/{id}"), moved, &token).await;

    let (status, body) = login(&graph).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["method"], json!("sms"));
    let message = next();
    assert_eq!(message["to"], json!("+263771234567"));
    let answer = json!({"temp_token": body["temp_token"], "code": message["code"]});
    let (status, body) = call(&graph, Method::POST, "/users/login/verify-mfa", answer, "").await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let token = body["access_token"].as_str().unwrap().to_string();

    // a recovery code turns the factor off, for somebody whose phone is gone
    let (status, body) = call(
        &graph,
        Method::POST,
        &disable,
        json!({"code": recovery}),
        &token,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");

    // a code for a new password is sent as well, and the answer is the same for an address nobody has
    let known = json!({"email": "rudo@example.com"});
    let reset = "/password/reset";
    let (status, told) = call(&graph, Method::POST, reset, known, "").await;
    assert_eq!(status, StatusCode::OK, "{told}");
    let message = next();
    assert_eq!(message["channel"], json!("email"));
    assert_eq!(message["purpose"], json!("password_reset"));
    let nobody = json!({"email": "nobody@example.com"});
    assert_eq!(call(&graph, Method::POST, reset, nobody, "").await.1, told);
    let (_, trail) = call(&graph, Method::GET, "/audit-logs", json!({}), &token).await;
    assert!(trail.to_string().contains("password.reset.requested"));
    assert!(
        !trail
            .to_string()
            .contains(message["code"].as_str().unwrap()),
        "{trail}"
    );
}
