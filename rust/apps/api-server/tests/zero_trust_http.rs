#![forbid(unsafe_code)]
//! zero-trust-data-service over HTTP: a policy set, a decision taken against it, and the decisions on record.

use axum::body::Body;
use axum::http::{Method, Request, StatusCode};
use p256::{
    ecdsa::SigningKey,
    pkcs8::{EncodePrivateKey, EncodePublicKey},
};
use security_services::zero_trust::receipt::{key_filename, verify_receipt};
use serde_json::{json, Value};
use std::{
    path::PathBuf,
    sync::{Arc, Once, OnceLock},
};
use store::fake::MemoryGraph;
use tower::ServiceExt;

struct Book {
    graph: Arc<MemoryGraph>,
    router: axum::Router,
    actor: Account,
    id: String,
    signing_key_path: PathBuf,
    public_key: Vec<u8>,
}

struct Account {
    id: String,
    token: String,
}

async fn account(router: &axum::Router, name: &str) -> Account {
    let (status, registered) = send(
        router,
        Request::post("/identity/users/register"),
        json!({"username": name, "email": format!("{name}@example.com"),
               "first_name": "Book", "last_name": "Admin", "password": "a fixture password"}),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{registered}");
    let (status, session) = send(
        router,
        Request::post("/identity/users/login"),
        json!({"username": name, "password": "a fixture password"}),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{session}");
    Account {
        id: registered["id"].as_str().unwrap().to_owned(),
        token: session["access_token"].as_str().unwrap().to_owned(),
    }
}

async fn send(
    router: &axum::Router,
    request: axum::http::request::Builder,
    payload: Value,
) -> (StatusCode, Value) {
    let request = request
        .header("content-type", "application/json")
        .body(Body::from(payload.to_string()))
        .unwrap();
    let response = router.clone().oneshot(request).await.unwrap();
    let status = response.status();
    let bytes = axum::body::to_bytes(response.into_body(), 1_000_000)
        .await
        .unwrap();
    (
        status,
        serde_json::from_slice(&bytes).unwrap_or(Value::Null),
    )
}

impl Book {
    async fn new() -> Self {
        static KEY: Once = Once::new();
        static KEY_DIRECTORY: OnceLock<PathBuf> = OnceLock::new();
        KEY.call_once(|| std::env::set_var("VIMBAI_JWT_SECRET", common::ids::service_id()));
        let key_directory = KEY_DIRECTORY.get_or_init(|| {
            let directory = std::env::temp_dir().join(common::ids::service_id());
            std::fs::create_dir(&directory).unwrap();
            std::env::set_var("VIMBAI_POLICY_SIGNING_KEY_DIRECTORY", &directory);
            directory
        });
        let graph = Arc::new(MemoryGraph::new());
        let router = vimbai_api::records::router(graph.clone());
        let actor = account(&router, "security-owner").await;
        let book = book_sync::sync::default_book(
            graph.as_ref(),
            &store::BookScope::new(&actor.id, ""),
            &json!({}),
        )
        .unwrap();
        let id = book["book"]["id"].as_str().unwrap().to_owned();
        let signing_key_path = key_directory.join(key_filename(&id));
        let fixture = SigningKey::from_slice(&[42; 32]).unwrap();
        std::fs::write(
            &signing_key_path,
            fixture.to_pkcs8_der().unwrap().as_bytes(),
        )
        .unwrap();
        let public_key = fixture
            .verifying_key()
            .to_public_key_der()
            .unwrap()
            .as_bytes()
            .to_vec();
        Self {
            graph,
            router,
            actor,
            id,
            signing_key_path,
            public_key,
        }
    }

    async fn call(&self, method: Method, uri: &str, payload: Value) -> (StatusCode, Value) {
        send(
            &self.router,
            Request::builder()
                .method(method)
                .uri(uri)
                .header("authorization", format!("Bearer {}", self.actor.token))
                .header("x-book-id", &self.id),
            payload,
        )
        .await
    }

    async fn get(&self, uri: &str) -> (StatusCode, Value) {
        self.call(Method::GET, uri, Value::Null).await
    }
}

#[tokio::test]
async fn a_policy_is_set_and_a_decision_is_taken_against_it() {
    let book = Book::new().await;
    let (status, policy) = book
        .call(
            Method::POST,
            "/access-policies",
            json!({
                "resource": "ledger",
                "required_roles": ["clerk"],
                "required_clearance": "internal",
                "mfa_required": false,
                "created_at": "2026-01-01T09:00:00Z"
            }),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{policy}");

    let (status, allowed) = book
        .call(
            Method::POST,
            "/evaluate",
            json!({
                "user_id": "person-1",
                "resource": "ledger",
                "user_roles": ["clerk"],
                "user_clearance": "confidential",
                "timestamp": "2026-01-02T09:00:00Z"
            }),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{allowed}");
    assert_eq!(allowed["granted"], json!(true));
    assert_eq!(allowed["policy_id"], policy["id"]);

    let attempt_id = allowed["id"].as_str().unwrap();
    let path = format!("/zero-trust-data/attempts/{attempt_id}/evidence");
    let (status, evidence) = book.get(&path).await;
    assert_eq!(status, StatusCode::OK, "{evidence}");
    assert_eq!(evidence["authoritative"], false);
    assert_eq!(evidence["reason_codes"], json!([]));
    assert!(evidence.get("user_id").is_none());
    assert!(evidence.get("actor_user_id").is_none());
    assert!(evidence.get("user_roles").is_none());
    assert!(evidence.get("source_ip").is_none());
    let digest = evidence["evidence_sha256"].as_str().unwrap();
    let (status, repeated) = book.get(&format!("{path}?expected_sha256={digest}")).await;
    assert_eq!(status, StatusCode::OK, "{repeated}");
    assert_eq!(repeated, evidence);
    let wrong = "f".repeat(64);
    assert_eq!(
        book.get(&format!("{path}?expected_sha256={wrong}")).await.0,
        StatusCode::CONFLICT
    );

    let (status, refused_decision) = book
        .call(
            Method::POST,
            "/evaluate",
            json!({
                "user_id": "person-2",
                "resource": "ledger",
                "user_roles": ["intern"],
                "user_clearance": "public",
                "timestamp": "2026-01-03T09:00:00Z"
            }),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{refused_decision}");
    assert_eq!(refused_decision["granted"], json!(false));
    assert_eq!(
        refused_decision["reason"],
        json!("Missing required role; Insufficient clearance")
    );
}

#[tokio::test]
async fn decisions_are_listed_and_another_books_policies_are_not_reachable() {
    let book = Book::new().await;
    let (_, policy) = book
        .call(
            Method::POST,
            "/access-policies",
            json!({"resource": "payroll", "mfa_required": false, "created_at": "2026-01-01T09:00:00Z"}),
        )
        .await;
    let policy_id = policy["id"].as_str().expect("an id");

    let (status, decided) = book
        .call(
            Method::POST,
            "/evaluate",
            json!({"user_id": "person-1", "resource": "payroll", "timestamp": "2026-01-02T09:00:00Z"}),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{decided}");
    assert_eq!(decided["granted"], json!(true), "no roles, no MFA asked");

    let (status, listed) = book.get("/attempts?limit=1").await;
    assert_eq!(status, StatusCode::OK, "{listed}");
    assert_eq!(listed.as_array().map(|held| held.len()), Some(1));

    let (status, theirs) = book.get("/attempts/user/person-1").await;
    assert_eq!(status, StatusCode::OK, "{theirs}");
    assert_eq!(theirs.as_array().map(|held| held.len()), Some(1));

    let (status, replaced) = book
        .call(
            Method::PUT,
            &format!("/access-policies/{policy_id}"),
            json!({"resource": "treasury"}),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{replaced}");
    assert_eq!(replaced["resource"], json!("treasury"));
    assert_eq!(replaced["mfa_required"], json!(true));

    let (status, gone) = book
        .call(
            Method::DELETE,
            &format!("/access-policies/{policy_id}"),
            json!({}),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{gone}");
    assert_eq!(gone["deleted"], json!(true));

    let (status, again) = book
        .call(
            Method::DELETE,
            &format!("/access-policies/{policy_id}"),
            json!({}),
        )
        .await;
    assert_eq!(status, StatusCode::NOT_FOUND, "{again}");
}

#[tokio::test]
async fn strict_evaluation_combines_policies_and_marks_the_attempt_as_synthetic() {
    let book = Book::new().await;
    for (id, roles) in [("older", json!([])), ("restricting", json!(["reviewer"]))] {
        let (status, policy) = book
            .call(
                Method::POST,
                "/zero-trust-data/policies",
                json!({
                    "id": id,
                    "resource": "ledger",
                    "required_roles": roles,
                    "required_clearance": "internal",
                    "mfa_required": false,
                    "created_at": if id == "older" { "2026-01-01" } else { "2026-01-02" }
                }),
            )
            .await;
        assert_eq!(status, StatusCode::OK, "{policy}");
    }
    let (status, result) = book
        .call(
            Method::POST,
            "/zero-trust-data/evaluate",
            json!({
                "policy_model": "all_applicable",
                "user_id": "simulated-person",
                "actor_user_id": "asserted-actor",
                "resource": "ledger",
                "user_clearance": "internal",
                "mfa_verified": true,
                "source_ip": "192.0.2.1"
            }),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{result}");
    assert_eq!(result["granted"], false);
    assert_eq!(result["authoritative"], false);
    assert_eq!(result["actor_user_id"], book.actor.id);
    assert_eq!(result["user_id"], "simulated-person");
    assert_eq!(result["evaluation_mode"], "simulation");
    assert_eq!(result["policy_ids"], json!(["older", "restricting"]));

    let (status, invalid) = book
        .call(
            Method::POST,
            "/zero-trust-data/evaluate",
            json!({
                "policy_model": "all_applicable",
                "user_id": "simulated-person",
                "resource": "ledger",
                "user_clearance": "unknown",
            }),
        )
        .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{invalid}");

    let (status, history) = book.get("/attempts/user/simulated-person").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(history.as_array().unwrap().len(), 1);
    assert_eq!(history[0]["evaluation_mode"], "simulation");
    assert_eq!(history[0]["authoritative"], false);
    assert_eq!(history[0]["actor_user_id"], book.actor.id);
}

#[tokio::test]
async fn attempt_history_cursors_walk_the_filtered_subject_without_repeating() {
    let book = Book::new().await;
    let mut ids = Vec::new();
    for subject in ["included", "other", "included", "included"] {
        let (status, attempt) = book
            .call(
                Method::POST,
                "/evaluate",
                json!({"user_id": subject, "resource": "ledger"}),
            )
            .await;
        assert_eq!(status, StatusCode::OK, "{attempt}");
        if subject == "included" {
            ids.push(attempt["id"].as_str().unwrap().to_owned());
        }
    }
    ids.sort();

    let book = Book {
        router: vimbai_api::pagination::guard(book.router),
        ..book
    };
    let base = "/attempts/user/included?limit=1";
    let mut uri = base.to_string();
    for (index, expected) in ids.iter().enumerate() {
        let (status, page) = book.get(&uri).await;
        assert_eq!(status, StatusCode::OK, "{page}");
        assert_eq!(page["items"][0]["id"], expected.as_str());
        assert_eq!(page["items"][0]["user_id"], "included");
        if index + 1 < ids.len() {
            let cursor = page["next_cursor"]
                .as_str()
                .expect("more matching attempts");
            uri = format!("{base}&cursor={cursor}");
        }
    }
}

#[tokio::test]
async fn replay_requires_current_security_authority_and_the_same_query() {
    let book = Book::new().await;
    let org_owner = account(&book.router, "another-owner").await;
    let created = tenancy::organisation::create(
        book.graph.as_ref(),
        &book.actor.id,
        json!({"name": "Security tests"}).as_object().unwrap(),
    )
    .unwrap();
    let org_id = created["organisation"]["id"].as_str().unwrap();
    tenancy::organisation::attach_book(book.graph.as_ref(), &book.actor.id, org_id, &book.id)
        .unwrap();
    tenancy::organisation::add_member(
        book.graph.as_ref(),
        &book.actor.id,
        org_id,
        json!({"user_id": org_owner.id, "role": "owner"})
            .as_object()
            .unwrap(),
    )
    .unwrap();
    let runtime = vimbai_api::routed(Some(book.graph.clone()));
    let request = |uri: &str| {
        Request::post(uri)
            .header("x-book-id", &book.id)
            .header("x-user-id", &book.actor.id)
            .header("idempotency-key", "security-policy-retry")
    };
    let authenticated =
        |uri: &str| request(uri).header("authorization", format!("Bearer {}", book.actor.token));
    let path = "/zero-trust-data/policies?resource=payroll";
    let (status, first) = send(&runtime, authenticated(path), json!({})).await;
    assert_eq!(status, StatusCode::OK, "{first}");
    let (status, retry) = send(&runtime, authenticated(path), json!({})).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(first, retry);
    let (status, _) = send(
        &runtime,
        authenticated("/zero-trust-data/policies?resource=ledger"),
        json!({}),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    let (status, _) = send(&runtime, request(path), json!({})).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);

    // The former organisation owner retains the old Book owner row. It
    // must neither authorize a fresh policy request nor expose the receipt.
    tenancy::organisation::add_member(
        book.graph.as_ref(),
        &org_owner.id,
        org_id,
        json!({"user_id": book.actor.id, "role": "member"})
            .as_object()
            .unwrap(),
    )
    .unwrap();
    let (status, _) = send(&runtime, authenticated(path), json!({})).await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    let (status, _) = send(
        &runtime,
        Request::get("/attempts")
            .header("x-book-id", &book.id)
            .header("authorization", format!("Bearer {}", book.actor.token)),
        Value::Null,
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN);
}

#[tokio::test]
async fn the_published_access_policy_list_is_distinct_from_provision_policies() {
    let book = Book::new().await;
    let (status, created) = book
        .call(
            Method::POST,
            "/zero-trust-data/policies",
            json!({"resource": "ledger"}),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{created}");
    let (status, listed) = book.get("/zero-trust-data/policies").await;
    assert_eq!(status, StatusCode::OK, "{listed}");
    assert_eq!(listed[0]["id"], created["id"]);

    let (status, provision) = send(
        &book.router,
        Request::get("/policies")
            .header("x-user-id", &book.actor.id)
            .header("x-book-id", &book.id),
        Value::Null,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{provision}");
    assert!(!provision
        .to_string()
        .contains(created["id"].as_str().unwrap()));
}

#[tokio::test]
async fn retirement_preserves_history_and_excludes_the_policy_from_simulation() {
    let book = Book::new().await;
    let path = "/zero-trust-data/policies/payroll";
    let (status, first) = book
        .call(
            Method::POST,
            "/zero-trust-data/policies",
            json!({"id": "payroll", "resource": "old", "mfa_required": false}),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{first}");
    let (status, active) = book
        .call(
            Method::PUT,
            path,
            json!({
                "expected_revision": first["revision"], "resource": "new", "mfa_required": false
            }),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{active}");
    let (status, _) = book
        .call(
            Method::PUT,
            path,
            json!({
                "expected_revision": first["revision"], "resource": "stale"
            }),
        )
        .await;
    assert_eq!(status, StatusCode::CONFLICT);
    let (status, preview) = book
        .call(
            Method::POST,
            "/evaluate",
            json!({"resource": "new", "user_id": "subject"}),
        )
        .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(preview["policy_revisions"], json!([active["revision"]]));
    let (status, retired) = book
        .call(
            Method::DELETE,
            &format!(
                "{path}?expected_revision={}",
                active["revision"].as_str().unwrap()
            ),
            Value::Null,
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{retired}");
    assert_eq!(book.get("/zero-trust-data/policies").await.1, json!([]));
    let (status, preview) = book
        .call(
            Method::POST,
            "/evaluate",
            json!({"resource": "new", "user_id": "subject"}),
        )
        .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(preview["granted"], false);
    let (status, history) = book.get(&format!("{path}/revisions")).await;
    assert_eq!(status, StatusCode::OK, "{history}");
    let rows = history.as_array().unwrap();
    assert_eq!(rows.len(), 2);
    let old = rows
        .iter()
        .find(|row| row["revision"] == first["revision"])
        .unwrap();
    assert_eq!(old["policy"]["resource"], "old");
    assert_eq!(old["successor"], active["revision"]);
    let prior = rows
        .iter()
        .find(|row| row["revision"] == active["revision"])
        .unwrap();
    assert_eq!(prior["policy"]["resource"], "new");
    assert_eq!(prior["successor"], retired["revision"]);
    assert_eq!(prior["archived_by"], book.actor.id);
}

#[tokio::test]
async fn protected_policy_changes_require_the_configured_distinct_reviewers() {
    let book = Book::new().await;
    let checker = account(&book.router, "policy-checker").await;
    let second = account(&book.router, "second-checker").await;
    let organisation = tenancy::organisation::create(
        book.graph.as_ref(),
        &book.actor.id,
        json!({"name": "Security approvals"}).as_object().unwrap(),
    )
    .unwrap();
    let org_id = organisation["organisation"]["id"].as_str().unwrap();
    tenancy::organisation::attach_book(book.graph.as_ref(), &book.actor.id, org_id, &book.id)
        .unwrap();
    tenancy::organisation::add_member(
        book.graph.as_ref(),
        &book.actor.id,
        org_id,
        json!({"user_id": checker.id, "role": "admin"})
            .as_object()
            .unwrap(),
    )
    .unwrap();

    tenancy::organisation::add_member(
        book.graph.as_ref(),
        &book.actor.id,
        org_id,
        json!({"user_id": second.id, "role": "admin"})
            .as_object()
            .unwrap(),
    )
    .unwrap();
    let base = "/zero-trust-data/policies";
    let policy = format!("{base}/protected");
    let drafts = format!("{policy}/proposals");
    let (status, first) = book
        .call(
            Method::POST,
            base,
            json!({
                "id": "protected", "resource": "old", "approval_required": true, "approval_quorum": 2,
            }),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{first}");
    assert_eq!(first["approval_required"], true);
    assert_eq!(
        book.call(
            Method::PUT,
            &policy,
            json!({
                "resource": "direct replacement", "approval_required": false,
            })
        )
        .await
        .0,
        StatusCode::FORBIDDEN,
    );
    assert_eq!(
        book.call(Method::DELETE, &policy, Value::Null).await.0,
        StatusCode::FORBIDDEN
    );

    let replacement = |resource: &str| {
        json!({
            "operation": "replace",
            "expected_revision": first["revision"],
            "policy": {"resource": resource, "required_clearance": "public", "mfa_required": false},
        })
    };
    let (status, proposed) = book
        .call(Method::POST, &drafts, replacement("reviewed"))
        .await;
    assert_eq!(status, StatusCode::OK, "{proposed}");
    let (status, other) = book
        .call(Method::POST, &drafts, replacement("competing"))
        .await;
    assert_eq!(status, StatusCode::OK, "{other}");
    assert_eq!(book.get(base).await.1[0]["resource"], "old");

    let draft = format!("{drafts}/{}", proposed["id"].as_str().unwrap());
    let approve = format!("{draft}/approve");
    let review_request = |method: Method, uri: &str| {
        Request::builder()
            .method(method)
            .uri(uri)
            .header("authorization", format!("Bearer {}", checker.token))
            .header("x-book-id", &book.id)
    };
    let (status, reviewed) = send(
        &book.router,
        review_request(Method::GET, &draft),
        Value::Null,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{reviewed}");
    assert_eq!(reviewed, proposed);
    let approval = json!({"digest": reviewed["digest"], "policy": {"resource": "ignored"}});
    assert_eq!(
        book.call(Method::POST, &approve, approval.clone()).await.0,
        StatusCode::FORBIDDEN
    );
    assert_eq!(
        send(
            &book.router,
            review_request(Method::POST, &approve),
            json!({"digest": other["digest"]})
        )
        .await
        .0,
        StatusCode::CONFLICT,
    );
    let disabled_key = book.signing_key_path.with_extension("disabled");
    std::fs::rename(&book.signing_key_path, &disabled_key).unwrap();
    let (status, _) = send(
        &book.router,
        review_request(Method::POST, &approve),
        approval.clone(),
    )
    .await;
    std::fs::rename(&disabled_key, &book.signing_key_path).unwrap();
    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(book.get(&draft).await.1["reviewers"], json!([]));

    let (status, pending) = send(
        &book.router,
        review_request(Method::POST, &approve),
        approval.clone(),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{pending}");
    assert_eq!(pending["activated"], false);
    assert_eq!(pending["reviewers"], json!([checker.id]));
    assert_eq!(book.get(base).await.1[0]["resource"], "old");
    let repeated = send(
        &book.router,
        review_request(Method::POST, &approve),
        approval.clone(),
    )
    .await;
    assert_eq!(repeated, (StatusCode::OK, pending));

    let (status, applied) = send(
        &book.router,
        Request::post(approve.as_str())
            .header("authorization", format!("Bearer {}", second.token))
            .header("x-book-id", &book.id),
        approval.clone(),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{applied}");
    assert_eq!(applied["activated"], true);
    assert_eq!(applied["policy"]["resource"], "reviewed");
    assert_eq!(applied["policy"]["approval_required"], true);
    assert_eq!(
        send(
            &book.router,
            review_request(Method::POST, &approve),
            approval
        )
        .await
        .0,
        StatusCode::CONFLICT,
    );
    let stale = format!("{drafts}/{}/approve", other["id"].as_str().unwrap());
    assert_eq!(
        send(
            &book.router,
            review_request(Method::POST, &stale),
            json!({"digest": other["digest"]})
        )
        .await
        .0,
        StatusCode::CONFLICT,
    );
    let (status, history) = book.get(&format!("{policy}/revisions")).await;
    assert_eq!(status, StatusCode::OK, "{history}");
    assert_eq!(history.as_array().unwrap().len(), 1);
    assert_eq!(history[0]["approval"]["proposal_id"], proposed["id"]);
    assert_eq!(history[0]["approval"]["proposed_by"], book.actor.id);
    assert_eq!(history[0]["approval"]["approved_by"], second.id);
    assert_eq!(
        history[0]["approval"]["reviewers"],
        json!([checker.id, second.id])
    );
    assert_eq!(history[0]["approval"]["quorum"], 2);
    assert_eq!(history[0]["approval"]["expires_at"], proposed["expires_at"]);
    let receipt = &applied["receipt"];
    assert_eq!(history[0]["approval"]["receipt"], *receipt);
    let verified = verify_receipt(&book.public_key, receipt).unwrap();
    assert_eq!(verified["book_id"], book.id);
    assert_eq!(verified["policy_id"], "protected");
    assert_eq!(verified["archive_id"], history[0]["id"]);
    assert_eq!(verified["previous_revision"], first["revision"]);
    assert_eq!(verified["revision"], applied["revision"]);
    assert_eq!(verified["reviewers"], history[0]["approval"]["reviewers"]);
    assert_eq!(verified["proposal_digest"], proposed["digest"]);
    assert_eq!(verified["policy"], applied["policy"]);
    assert_eq!(verified["retired"], false);
    let mut tampered = receipt.clone();
    tampered["payload"] = json!(receipt["payload"]
        .as_str()
        .unwrap()
        .replace("reviewed", "tampered"));
    assert!(verify_receipt(&book.public_key, &tampered).is_err());
}
