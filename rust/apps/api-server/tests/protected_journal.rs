#![forbid(unsafe_code)]

use std::num::NonZeroUsize;

use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine as _};
use p256::{
    ecdsa::{signature::Signer, Signature, SigningKey},
    pkcs8::EncodePublicKey,
};
use security_services::{
    context::{
        actor::Actor, authentication_evidence::AuthenticationEvidence, book::Book,
        builder::SecurityContext, organisation::Organisation, provenance::Provenance,
    },
    evaluation::EvaluationBudget,
    policies::{
        registry::{SnapshotBudget, AUTHORITY_DOCUMENT_KIND},
        repositories::AuthorityRepository,
    },
};
use serde_json::{json, Value};
use store::{
    sqlite::SqliteGraph, BookScope, Records, StoreError, JOURNAL_APPROVAL_CONSUMPTION,
    JOURNAL_ENTRY, JOURNAL_LINE, JOURNAL_SECURITY_EVIDENCE,
};

fn envelope(signer: &SigningKey, now: u64, previous: Option<&str>, deny: bool) -> String {
    scoped_envelope(signer, now, previous, deny, "book", "actor")
}

fn scoped_envelope(
    signer: &SigningKey,
    now: u64,
    previous: Option<&str>,
    deny: bool,
    book: &str,
    actor: &str,
) -> String {
    let namespace = format!("vimbai.book:{book}");
    let payload = json!({
        "kind": AUTHORITY_DOCUMENT_KIND,
        "book_id": book, "organisation_id": null, "publisher_id": actor,
        "previous_revision": previous, "effective_at": now, "expires_at": now + 300,
        "roles": [{
            "id": "poster", "organization_id": namespace, "name": "poster", "description": "",
            "permissions": ["journal:post"], "denies": [], "inherits": [],
            "created_at_micros": 0, "builtin": false
        }],
        "role_assignments": [{
            "id": "assigned", "user_id": actor, "organization_id": namespace,
            "role_id": "poster", "assigned_at_micros": 0, "assigned_by": actor, "expires_at_micros": 0
        }],
        "attribute_default": "allow", "attribute_rules": [],
        "book_rules": [{
            "resource_type": "journal", "action": "post", "deny": deny, "any_of_roles": [],
            "verified_addresses": [], "require_mfa": false, "require_device": false
        }]
    });
    sign_document(signer, &payload)
}

fn sign_document(signer: &SigningKey, document: &Value) -> String {
    let payload = document.to_string();
    let signature: Signature = signer.sign(payload.as_bytes());
    let signature = signature.normalize_s().unwrap_or(signature);
    json!({
        "algorithm": "ES256", "payload": payload,
        "key_id": common::hash::sha256_hex(signer.verifying_key().to_encoded_point(true).as_bytes()),
        "signature": URL_SAFE_NO_PAD.encode(signature.to_bytes())
    }).to_string()
}

fn posting_warning(namespace: &str, amount: &str) -> Value {
    json!({
        "id": "journal-warning", "organization_id": namespace, "resource_type": "journal",
        "name": "journal amount warning", "description": "", "condition_field": "amount",
        "condition_operator": ">", "condition_value": amount, "effect": "warn",
        "message": "", "enabled": true, "priority": 0, "action": "post",
    })
}

fn require_warning_challenge(error: StoreError) -> String {
    let StoreError::Invalid(reason) = error else {
        panic!("warning challenge expected, got {error}");
    };
    security_services::obligations::audit::warning_challenge(&reason)
        .unwrap()
        .to_owned()
}

#[test]
fn protected_post_commits_journal_and_evidence_and_rejects_stale_authority() {
    let graph = SqliteGraph::in_memory().unwrap();
    let scope = BookScope::new("actor", "book");
    let signer = SigningKey::from_slice(&[61; 32]).unwrap();
    let public = signer.verifying_key().to_public_key_der().unwrap();
    let now = common::clock::unix_seconds().unwrap();
    let authentication = AuthenticationEvidence::from_verified_identity(
        Actor::from_identity("actor".into()).unwrap(),
        Provenance::LocalAuthentication,
        now as i64,
        now as i64 + 300,
    )
    .unwrap();
    let book = Book::from_tenancy(
        scope.clone(),
        "book",
        Organisation::from_tenancy(None).unwrap(),
    )
    .unwrap();
    let context =
        SecurityContext::from_admission(authentication, book, None, None, now as i64).unwrap();
    let repository = AuthorityRepository::for_configured_book(
        &graph,
        "book",
        public.as_bytes(),
        SnapshotBudget {
            envelope_bytes: NonZeroUsize::new(20_000).unwrap(),
            records: NonZeroUsize::new(64).unwrap(),
        },
    );
    let initial: Value = serde_json::from_str(&envelope(&signer, now, None, false)).unwrap();
    let mut policy: Value = serde_json::from_str(initial["payload"].as_str().unwrap()).unwrap();
    policy["attribute_rules"] = json!([posting_warning("vimbai.book:book", "0")]);
    let first = repository
        .activate(&context, None, &sign_document(&signer, &policy))
        .unwrap();
    let authority = repository.load_pinned(&context, &first).unwrap();
    for (number, name, classification, side) in [
        ("1000", "Cash", "asset", "debit"),
        ("4000", "Sales", "revenue", "credit"),
    ] {
        accounting::ledger_book::create_account(
            &graph, &scope,
            &json!({"account_number": number, "name": name, "account_type": classification, "normal_balance": side}),
        ).unwrap();
    }
    let payload = json!({
        "entry_date": "2026-12-02",
        "lines": [
            {"account_number": "1000", "debit": "9007199254740993.000001"},
            {"account_number": "4000", "credit": "9007199254740993.000001"}
        ]
    });
    let mut unguarded = payload.clone();
    unguarded["status"] = json!("posted");
    assert!(matches!(
        accounting::ledger_book::create_entry(&graph, &scope, &unguarded),
        Err(StoreError::Forbidden(_))
    ));
    let budget = EvaluationBudget {
        rules: NonZeroUsize::new(20).unwrap(),
        decimal_digits: NonZeroUsize::new(40).unwrap(),
    };
    let post = |payload: &Value, key| {
        vimbai_api::accounting_book::post_protected_journal(
            &graph, &context, &authority, payload, key, budget,
        )
    };
    let challenge = require_warning_challenge(post(&payload, "request-1").unwrap_err());
    assert!(Records::new(&graph, JOURNAL_ENTRY)
        .list(&scope, 2)
        .unwrap()
        .is_empty());
    let mut acknowledged = payload.clone();
    acknowledged["security_warning_acknowledgement"] = json!(challenge);
    let mut changed = acknowledged.clone();
    changed["description"] = json!("changed after acknowledgement");
    assert_ne!(
        require_warning_challenge(post(&changed, "request-1").unwrap_err()),
        challenge
    );
    assert_ne!(
        require_warning_challenge(post(&acknowledged, "request-2").unwrap_err()),
        challenge
    );
    let entry = post(&acknowledged, "request-1").unwrap();
    assert_eq!(post(&acknowledged, "request-1").unwrap()["id"], entry["id"]);
    repository
        .activate(
            &context,
            Some(&first),
            &envelope(&signer, now, Some(&first), true),
        )
        .unwrap();
    assert!(matches!(
        post(&acknowledged, "request-1"),
        Err(StoreError::Conflict(_))
    ));

    let entries = Records::new(&graph, JOURNAL_ENTRY)
        .list(&scope, 10)
        .unwrap();
    let lines = Records::new(&graph, JOURNAL_LINE).list(&scope, 10).unwrap();
    let evidence = Records::new(&graph, JOURNAL_SECURITY_EVIDENCE)
        .list(&scope, 10)
        .unwrap();
    assert_eq!((entries.len(), lines.len(), evidence.len()), (1, 2, 1));
    assert_eq!(evidence[0]["journal_id"], entry["id"]);
    assert_eq!(evidence[0]["journal_hash"], entry["entry_hash"]);
    assert_eq!(evidence[0]["authority_revision"], first.as_str());
    assert_eq!(
        evidence[0]["warning_acknowledgement_sha256"],
        common::hash::sha256_hex(challenge.as_bytes())
    );
    assert!(entries[0].get("security_warning_acknowledgement").is_none());
}

#[tokio::test]
async fn protected_http_post_checks_the_bearer_before_replaying() {
    use axum::{
        body::Body,
        http::{Request, StatusCode},
    };
    use base64::engine::general_purpose::STANDARD;
    use serde_json::Value;
    use std::sync::Arc;
    use tower::ServiceExt;
    use vimbai_api::records::GraphHandle;

    async fn send(
        router: &axum::Router,
        request: axum::http::request::Builder,
        body: &Value,
    ) -> (StatusCode, Value) {
        let request = request
            .header("content-type", "application/json")
            .body(Body::from(body.to_string()))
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

    let directory = std::env::temp_dir().join(common::ids::service_id());
    std::fs::create_dir(&directory).unwrap();
    let old_trust = std::env::var_os("VIMBAI_JOURNAL_TRUST_DIRECTORY");
    let old_secret = std::env::var_os("VIMBAI_JWT_SECRET");
    std::env::set_var("VIMBAI_JOURNAL_TRUST_DIRECTORY", &directory);
    std::env::set_var("VIMBAI_JWT_SECRET", common::ids::service_id());
    let graph = Arc::new(SqliteGraph::in_memory().unwrap());
    let handle: GraphHandle = graph.clone();
    let router = vimbai_api::tenancy_gate::guard(
        vimbai_api::idempotency::guard(vimbai_api::records::router(handle.clone()), handle.clone()),
        handle,
    );
    let credentials = json!({"username": "poster", "password": "a fixture password"});
    let (registered, user) = send(
        &router, Request::post("/identity/users/register"),
        &json!({ "username": "poster", "password": "a fixture password", "email": "poster@example.com",
                 "first_name": "Journal", "last_name": "Poster" }),
    ).await;
    assert_eq!(registered, StatusCode::CREATED, "{user}");
    let (logged_in, login) = send(
        &router,
        Request::post("/identity/users/login"),
        &credentials,
    )
    .await;
    assert_eq!(logged_in, StatusCode::OK, "{login}");
    let token = login["access_token"].as_str().unwrap();
    let actor = user["id"].as_str().unwrap();
    let book =
        book_sync::sync::default_book(graph.as_ref(), &BookScope::new(actor, ""), &json!({}))
            .unwrap();
    let book_id = book["book"]["id"].as_str().unwrap();
    let scope = BookScope::new(actor, book_id);
    let signer = SigningKey::from_slice(&[62; 32]).unwrap();
    let public = signer.verifying_key().to_public_key_der().unwrap();
    let now = common::clock::unix_seconds().unwrap();
    let authentication = AuthenticationEvidence::from_verified_identity(
        Actor::from_identity(actor.into()).unwrap(),
        Provenance::HostedAccessToken,
        now as i64,
        now as i64 + 300,
    )
    .unwrap();
    let book = Book::from_tenancy(
        scope.clone(),
        book_id,
        Organisation::from_tenancy(None).unwrap(),
    )
    .unwrap();
    let context =
        SecurityContext::from_admission(authentication, book, None, None, now as i64).unwrap();
    let repository = AuthorityRepository::for_configured_book(
        graph.as_ref(),
        book_id,
        public.as_bytes(),
        SnapshotBudget {
            envelope_bytes: NonZeroUsize::new(20_000).unwrap(),
            records: NonZeroUsize::new(64).unwrap(),
        },
    );
    let initial: Value =
        serde_json::from_str(&scoped_envelope(&signer, now, None, false, book_id, actor)).unwrap();
    let mut policy: Value = serde_json::from_str(initial["payload"].as_str().unwrap()).unwrap();
    policy["roles"][0]["permissions"] = json!([
        "journal:post",
        "journal:reverse",
        "period:close",
        "period:reopen",
        "journal:read",
        "journal:list",
        "account:read",
        "report:general-ledger",
        "report:trial-balance",
        "report:income-statement",
        "report:cash-flow",
        "report:bank-reconciliation-list",
        "report:bank-reconciliation-latest",
        "report:bank-reconciliation-create",
        "report:closed-periods",
        "report:account-ledger",
        "report:account-postings",
        "report:account-period-activity",
        "report:ledger-integrity",
        "report:ledger-checkpoint-candidate",
        "report:ledger-recovery-readiness",
        "sync-device:quarantine",
        "book-share:invite",
    ]);
    let base_rule = policy["book_rules"][0].clone();
    for action in ["close", "reopen"] {
        let mut rule = base_rule.clone();
        rule["resource_type"] = json!("period");
        rule["action"] = json!(action);
        policy["book_rules"].as_array_mut().unwrap().push(rule);
    }
    for (resource, action) in [
        ("journal", "read"),
        ("journal", "list"),
        ("account", "read"),
        ("account", "list"),
    ] {
        let mut rule = base_rule.clone();
        rule["resource_type"] = json!(resource);
        rule["action"] = json!(action);
        policy["book_rules"].as_array_mut().unwrap().push(rule);
    }
    for action in [
        "general-ledger",
        "trial-balance",
        "income-statement",
        "balance-sheet",
        "cash-flow",
        "bank-reconciliation-list",
        "bank-reconciliation-latest",
        "bank-reconciliation-create",
        "closed-periods",
        "account-ledger",
        "account-postings",
        "account-period-activity",
        "ledger-integrity",
        "ledger-checkpoint-candidate",
        "ledger-recovery-readiness",
    ] {
        let mut rule = base_rule.clone();
        rule["resource_type"] = json!("report");
        rule["action"] = json!(action);
        policy["book_rules"].as_array_mut().unwrap().push(rule);
    }
    policy["attribute_rules"] = json!([posting_warning(&format!("vimbai.book:{book_id}"), "60")]);
    policy["external_sharing"] = json!(true);
    let mut invitation_rule = base_rule.clone();
    invitation_rule["resource_type"] = json!("book-share");
    invitation_rule["action"] = json!("invite");
    policy["book_rules"]
        .as_array_mut()
        .unwrap()
        .push(invitation_rule);
    let mut quarantine_rule = base_rule.clone();
    quarantine_rule["resource_type"] = json!("sync-device");
    quarantine_rule["action"] = json!("quarantine");
    policy["book_rules"]
        .as_array_mut()
        .unwrap()
        .push(quarantine_rule);
    let mut reversal_rule = base_rule;
    reversal_rule["action"] = json!("reverse");
    policy["book_rules"]
        .as_array_mut()
        .unwrap()
        .push(reversal_rule);
    let delegation_root = SigningKey::from_slice(&[63; 32]).unwrap();
    let delegation_leaf = SigningKey::from_slice(&[64; 32]).unwrap();
    let root_spki = delegation_root.verifying_key().to_public_key_der().unwrap();
    let leaf_spki = delegation_leaf.verifying_key().to_public_key_der().unwrap();
    let delegation_epoch = common::hash::sha256_hex(b"delegation configuration");
    let mut assignment = policy["role_assignments"][0].clone();
    assignment["id"] = json!("delegation-root-assignment");
    assignment["user_id"] = json!("delegation-root");
    policy["role_assignments"]
        .as_array_mut()
        .unwrap()
        .push(assignment);
    policy["journal_delegation"] = json!({
        "root_principal": "delegation-root",
        "root_spki_der_base64": STANDARD.encode(root_spki.as_bytes()),
        "maximum_operations": 1, "remaining_hops": 1, "maximum_links": 2,
        "maximum_grant_bytes": 4000, "maximum_chain_bytes": 8000, "maximum_proof_bytes": 4000,
        "challenge_seconds": 120,
        "revocations": {"epoch": delegation_epoch, "revoked_grants": [], "revoked_keys": []},
    });
    for (account, date, created_at) in [
        ("1000", "2026-12-01", "2026-12-01T00:00:00"),
        ("1000", "2026-12-02", "2026-12-02T10:00:00"),
        ("1000", "2026-12-02", "2026-12-02T11:00:00"),
        ("1001", "2026-12-03", "2026-12-03T11:00:00"),
    ] {
        Records::new(graph.as_ref(), store::BANK_RECONCILIATION).create(&scope, &json!({
            "bank_account_number": account, "statement_date": date, "created_at": created_at,
            "statement_balance": "50.000000", "reconciled_by": "private-actor",
            "journal_entries": [{"debit": "50.000000", "description": "Matched", "private": "restricted"}]
        })).unwrap();
    }
    let other_book = BookScope::new(actor, "foreign-book");
    Records::new(graph.as_ref(), store::BANK_RECONCILIATION)
        .create(
            &other_book,
            &json!({
                "bank_account_number": "1000", "statement_date": "2026-12-04",
                "journal_entries": [], "statement_balance": "100.000000"
            }),
        )
        .unwrap();

    let revision = repository
        .activate(&context, None, &sign_document(&signer, &policy))
        .unwrap();
    let filename = format!(
        "{}.json",
        store::journal_security::security_authority_head_id(book_id)
    );
    let trust_path = directory.join(filename);
    let mut trust_config = json!({
        "book_id": book_id, "organisation_id": null, "revision": revision,
        "keys": [{
            "spki_der_base64": STANDARD.encode(public.as_bytes()), "not_before": now,
            "publish_until": now + 300, "verify_until": now + 600,
        }],
        "authority_envelope_bytes": 20000, "authority_records": 64, "evaluation_rules": 32,
        "decimal_digits": 40, "ledger_read_page_limit": 2, "ledger_read_line_limit": 4,
        "journal_amount_limits": {"max_lines": 8, "max_operand_bytes": 24, "max_scan_work": 32},
    });
    std::fs::write(&trust_path, trust_config.to_string()).unwrap();
    let (registered, recipient) = send(
        &router,
        Request::post("/identity/users/register"),
        &json!({ "username": "invitee", "password": "a distinct fixture password",
                 "email": "invitee@example.com", "first_name": "Book", "last_name": "Invitee" }),
    )
    .await;
    assert_eq!(registered, StatusCode::CREATED, "{recipient}");
    let recipient = recipient["id"].as_str().unwrap();
    let invitation =
        json!({"user_id": recipient, "role": "viewer", "wrapped_book_key": "fixture-wrapped"});
    let invite_request = || {
        Request::post(format!("/books/{book_id}/members"))
            .header("idempotency-key", "invite-key")
            .header("x-user-id", actor)
    };
    let (status, receipt) = send(
        &router,
        invite_request().header("authorization", format!("Bearer {token}")),
        &invitation,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{receipt}");
    assert_eq!(receipt["role"], "viewer");
    let (status, _) = send(&router, invite_request(), &invitation).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    let (status, replay) = send(
        &router,
        invite_request().header("authorization", format!("Bearer {token}")),
        &invitation,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{replay}");
    assert_eq!(receipt, replay);
    let mut changed = invitation.clone();
    changed["wrapped_book_key"] = json!("substituted-key");
    let (status, refusal) = send(
        &router,
        invite_request().header("authorization", format!("Bearer {token}")),
        &changed,
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{refusal}");
    let memberships = book_sync::sync::membership_for(graph.as_ref(), book_id, recipient)
        .unwrap()
        .unwrap();
    assert_eq!(memberships["status"], "invited");
    use store::shared::SharedRecords;
    let keys = SharedRecords::new(graph.as_ref(), book_sync::sync::METADATA)
        .where_eq(book_id, "key", &json!(format!("_wrapped_key:{recipient}")))
        .unwrap();
    assert_eq!(keys.len(), 1);
    assert_eq!(keys[0]["value"], "fixture-wrapped");
    let audit = SharedRecords::new(graph.as_ref(), book_sync::sync::AUDIT)
        .where_eq(book_id, "action", &json!("member.invited"))
        .unwrap();
    assert_eq!(audit.len(), 1);
    for (number, name, classification, side) in [
        ("1000", "Cash", "asset", "debit"),
        ("4000", "Sales", "revenue", "credit"),
    ] {
        accounting::ledger_book::create_account(graph.as_ref(), &scope, &json!({
            "account_number": number, "name": name, "account_type": classification, "normal_balance": side,
        })).unwrap();
    }
    Records::new(graph.as_ref(), store::CASH_BANK_ACCOUNT).create(&scope, &json!({
        "account_code": "1000", "account_name": "Cash", "current_balance": "50.000000", "is_active": true
    })).unwrap();
    let body = json!({"entry_date": "2026-12-02", "status": "posted", "lines": [
        {"account_number": "1000", "debit": "50"}, {"account_number": "4000", "credit": "50"}
    ]});
    let request = || {
        Request::post("/accounting/journal-entries")
            .header("x-book-id", book_id)
            .header("idempotency-key", "first-journal")
    };
    for (field, value) in [
        ("currency", json!("USD")),
        ("rounding_policy", json!("half_even")),
    ] {
        let mut invalid = body.clone();
        invalid["lines"][0][field] = value;
        let (status, refusal) = send(
            &router,
            request().header("authorization", format!("Bearer {token}")),
            &invalid,
        )
        .await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{refusal}");
    }
    let mut oversized = body.clone();
    oversized["lines"][0]["debit"] = json!("1234567890123");
    oversized["lines"][1]["credit"] = json!("1234567890123");
    let (status, refusal) = send(
        &router,
        request().header("authorization", format!("Bearer {token}")),
        &oversized,
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{refusal}");
    assert!(refusal
        .to_string()
        .contains("security.journal.amount_input_budget_exhausted"));
    assert!(Records::new(graph.as_ref(), JOURNAL_ENTRY)
        .list(&scope, 1)
        .unwrap()
        .is_empty());

    let mut warned = body.clone();
    warned["lines"][0]["debit"] = json!("61");
    warned["lines"][1]["credit"] = json!("61");
    let (status, warning) = send(
        &router,
        request().header("authorization", format!("Bearer {token}")),
        &warned,
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(
        warning["code"],
        "security.journal.warning_acknowledgement_required"
    );
    assert_eq!(warning["challenge"].as_str().unwrap().len(), 64);
    assert!(Records::new(graph.as_ref(), JOURNAL_ENTRY)
        .list(&scope, 2)
        .unwrap()
        .is_empty());

    let (status, first) = send(
        &router,
        request()
            .header("authorization", format!("Bearer {token}"))
            .header("x-user-id", "forged-actor"),
        &body,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{first}");
    let (status, _) = send(&router, request().header("x-user-id", actor), &body).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    let (status, replay) = send(
        &router,
        request().header("authorization", format!("Bearer {token}")),
        &body,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{replay}");
    assert_eq!(replay["id"], first["id"]);
    let change_period = |path: &str, key: &str| {
        Request::post(path)
            .header("x-book-id", book_id)
            .header("idempotency-key", key)
    };
    let close_path = "/accounting/closed-periods";
    let reopen_path = "/records/accounting/closed-periods/reopen";
    let close = json!({"period": "2026-12", "closes_on": "2026-12-05", "closed_by": "forged"});
    let reopen = json!({"period": "2026-12", "reopened_on": "2026-12-05", "reason": "correction", "reopened_by": "forged"});
    let bearer = format!("Bearer {token}");
    let (status, _) = send(
        &router,
        change_period(close_path, "close-dec").header("x-user-id", actor),
        &close,
    )
    .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    let (status, closed) = send(
        &router,
        change_period(close_path, "close-dec").header("authorization", bearer.as_str()),
        &close,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{closed}");
    assert_eq!(closed["closed_by"], actor);

    let (status, _) = send(
        &router,
        Request::get(close_path)
            .header("x-book-id", book_id)
            .header("x-user-id", actor),
        &Value::Null,
    )
    .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    let period_read = || {
        Request::get("/records/accounting/closed-periods")
            .header("x-book-id", book_id)
            .header("authorization", bearer.as_str())
    };
    let (status, periods) = send(&router, period_read(), &Value::Null).await;
    assert_eq!(status, StatusCode::OK, "{periods}");
    assert_eq!(periods["closed_months"], json!(["2026-12"]));
    assert_eq!(periods["open_from"], "2027-01-01");
    assert!(periods["closed"][0].get("closed_by").is_none());

    let (status, rejected) = send(
        &router,
        Request::post("/accounting/journal-entries")
            .header("authorization", bearer.as_str())
            .header("x-book-id", book_id)
            .header("idempotency-key", "new-effect-while-closed"),
        &body,
    )
    .await;
    assert!(
        matches!(
            status,
            StatusCode::CONFLICT | StatusCode::UNPROCESSABLE_ENTITY
        ),
        "{rejected}"
    );

    let (status, _) = send(
        &router,
        change_period(reopen_path, "close-dec").header("authorization", bearer.as_str()),
        &reopen,
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    let (status, reopened) = send(
        &router,
        change_period(reopen_path, "reopen-dec").header("authorization", bearer.as_str()),
        &reopen,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{reopened}");
    assert_eq!(reopened["id"], closed["id"]);
    assert_eq!(reopened["reopened_by"], actor);
    let (status, periods) = send(&router, period_read(), &Value::Null).await;
    assert_eq!(status, StatusCode::OK, "{periods}");
    assert_eq!(periods["closed_months"], json!([]));
    assert_eq!(periods["closed"][0]["reopened_on"], "2026-12-05");

    let (status, historic_close) = send(
        &router,
        change_period(close_path, "close-dec").header("authorization", bearer.as_str()),
        &close,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{historic_close}");
    assert_eq!(historic_close, closed);
    assert!(accounting::periods::closed_months(graph.as_ref(), &scope)
        .unwrap()
        .is_empty());
    assert_eq!(
        Records::new(graph.as_ref(), store::PERIOD_SECURITY_EVIDENCE)
            .list(&scope, 5)
            .unwrap()
            .len(),
        2
    );
    let original_id = first["id"].as_str().unwrap();
    let reversal_path = format!("/records/accounting/journal-entries/{original_id}/reverse");
    let reversal_request = |key: &str| {
        Request::post(reversal_path.as_str())
            .header("x-book-id", book_id)
            .header("idempotency-key", key)
    };
    let dated = json!({"entry_date": "2026-12-05"});
    let (status, _) = send(
        &router,
        reversal_request("reverse-one").header("x-user-id", actor),
        &dated,
    )
    .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    let authorise = |key: &str| reversal_request(key).header("authorization", bearer.as_str());
    let (status, reversal) = send(&router, authorise("reverse-one"), &dated).await;
    assert_eq!(status, StatusCode::OK, "{reversal}");
    assert_eq!(reversal["reverses_entry_id"], original_id);
    assert_eq!(reversal["lines"][0]["credit"], first["lines"][0]["debit"]);
    assert_eq!(reversal["lines"][1]["debit"], first["lines"][1]["credit"]);
    let (status, retry) = send(&router, authorise("reverse-one"), &dated).await;
    assert_eq!(status, StatusCode::OK, "{retry}");
    assert_eq!(retry["id"], reversal["id"]);
    let (status, _) = send(
        &router,
        authorise("reverse-one"),
        &json!({"entry_date": "2026-12-06"}),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    let (status, _) = send(&router, authorise("different-reversal-key"), &dated).await;
    assert_eq!(status, StatusCode::CONFLICT);
    use security_services::cryptographic_policy::domain_separation::DocumentPurpose;
    let journal = json!({
        "entry_date": "2026-12-05", "description": "delegated effect",
        "lines": [{"account_number": "1000", "debit": "50.000001"}, {"account_number": "4000", "credit": "50.000001"}],
    });
    let challenge_request = |path: &str, key: &str| {
        Request::post(path)
            .header("authorization", bearer.as_str())
            .header("x-book-id", book_id)
            .header("idempotency-key", key)
    };
    let delegated_path = "/records/accounting/delegated-journals";
    let issue_path = "/accounting/journal-delegation-challenges";
    let (status, challenge) = send(
        &router,
        challenge_request(issue_path, "delegation-nonce"),
        &json!({
            "journal": journal,
        }),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{challenge}");
    let build_proof = |challenge: &Value, grant_expiry: u64| {
        let grant = json!({
            "kind": DocumentPurpose::DelegationGrant.kind(), "issuer": "delegation-root", "delegate": actor,
            "delegate_key": common::hash::sha256_hex(delegation_leaf.verifying_key().to_encoded_point(true).as_bytes()),
            "parent": null, "policy_revision": revision, "revocation_epoch": delegation_epoch,
            "book_id": book_id, "organisation_id": null, "device_id": null,
            "operations": ["journal:post"], "starts_at": now, "expires_at": grant_expiry,
            "maximum_operations": 1, "remaining_hops": 0,
        });
        let proof = json!({
            "kind": DocumentPurpose::DelegationOperationProof.kind(),
            "grant_digest": common::hash::sha256_hex(grant.to_string().as_bytes()),
            "nonce": challenge["nonce"], "command_sha256": challenge["command_sha256"],
            "operation": "journal:post", "device_id": null, "ordinal": 1,
        });
        json!({
            "journal": journal, "nonce": challenge["nonce"], "proof": sign_document(&delegation_leaf, &proof),
            "grants": [{"envelope": sign_document(&delegation_root, &grant), "issuer_spki_base64": STANDARD.encode(root_spki.as_bytes())}],
            "leaf_spki_base64": STANDARD.encode(leaf_spki.as_bytes()),
        })
    };
    let proof = build_proof(&challenge, now + 180);
    let mut substituted = proof.clone();
    substituted["journal"]["description"] = json!("different protected command");
    let (status, _) = send(
        &router,
        challenge_request(delegated_path, "delegated-one"),
        &substituted,
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN);

    let (status, delegated) = send(
        &router,
        challenge_request(delegated_path, "delegated-one"),
        &proof,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{delegated}");
    let (status, replay) = send(
        &router,
        challenge_request(delegated_path, "delegated-one"),
        &proof,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{replay}");
    assert_eq!(replay["id"], delegated["id"]);
    let (status, _) = send(
        &router,
        challenge_request(delegated_path, "nonce-reuse"),
        &proof,
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT);
    let (status, another) = send(
        &router,
        challenge_request(issue_path, "sibling-nonce"),
        &json!({
            "journal": journal,
        }),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{another}");
    let sibling = build_proof(&another, now + 181);
    let (status, _) = send(
        &router,
        challenge_request(delegated_path, "root-quota-exhausted"),
        &sibling,
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT);
    assert_eq!(
        Records::new(graph.as_ref(), store::DELEGATION_USE_RECEIPT)
            .list(&scope, 5)
            .unwrap()
            .len(),
        1
    );
    assert_eq!(
        Records::new(graph.as_ref(), store::DELEGATION_QUOTA_COUNTER)
            .list(&scope, 5)
            .unwrap()
            .len(),
        2
    );
    let read = |path: &str| Request::get(path).header("x-book-id", book_id);
    let authorised_read = |path: &str| read(path).header("authorization", bearer.as_str());
    let path = "/accounting/journal-entries?limit=1";
    let (status, _) = send(&router, read(path).header("x-user-id", actor), &Value::Null).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);

    let (status, page) = send(&router, authorised_read(path), &Value::Null).await;
    assert_eq!(status, StatusCode::OK, "{page}");
    assert_eq!(page["has_more"], true);
    assert!(page["items"][0].get("lines").is_none());
    let after = page["next_after_id"].as_str().unwrap();
    assert_eq!(page["items"][0]["id"], after);
    let next = format!("/records/accounting/journal-entries?limit=1&after_id={after}");
    let (status, page) = send(&router, authorised_read(&next), &Value::Null).await;
    assert_eq!(status, StatusCode::OK, "{page}");
    assert_ne!(page["items"][0]["id"], after);

    let entry_id = first["id"].as_str().unwrap();
    let detail_path = format!("/accounting/journal-entries/{entry_id}");
    let (status, detail) = send(&router, authorised_read(&detail_path), &Value::Null).await;
    assert_eq!(status, StatusCode::OK, "{detail}");
    assert_eq!(detail["id"], entry_id);
    assert_eq!(detail["lines"].as_array().unwrap().len(), 2);
    assert_eq!(detail["lines"][0]["debit"], first["lines"][0]["debit"]);
    assert!(detail.get("user_id").is_none());

    let (status, account) = send(
        &router,
        authorised_read("/accounting/accounts/1000"),
        &Value::Null,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{account}");
    assert_eq!(account["account_number"], "1000");
    let (status, _) = send(
        &router,
        authorised_read("/accounting/accounts"),
        &Value::Null,
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    let (status, _) = send(
        &router,
        authorised_read("/accounting/journal-entries?limit=3"),
        &Value::Null,
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);

    let trial_path = "/records/accounting/trial-balance?as_of_date=2026-12-02";
    let (status, _) = send(
        &router,
        read(trial_path).header("x-user-id", actor),
        &Value::Null,
    )
    .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    let (status, trial) = send(&router, authorised_read(trial_path), &Value::Null).await;
    assert_eq!(status, StatusCode::OK, "{trial}");
    assert_eq!(trial["total_debits"], first["lines"][0]["debit"]);
    assert_eq!(trial["total_credits"], trial["total_debits"]);
    assert_eq!(trial["is_balanced"], true);
    let income = "/accounting/income-statement?start_date=2026-12-01&end_date=2026-12-02";
    let (status, report) = send(&router, authorised_read(income), &Value::Null).await;
    assert_eq!(status, StatusCode::OK, "{report}");
    assert_eq!(report["net_income"], trial["total_debits"]);
    let account = "/accounting/general-ledger?account_number=1000&end_date=2026-12-02";
    let (status, report) = send(&router, authorised_read(account), &Value::Null).await;
    assert_eq!(status, StatusCode::OK, "{report}");
    assert_eq!(report["account_count"], 1);
    assert_eq!(report["movement_count"], 1);
    let (status, _) = send(
        &router,
        authorised_read("/accounting/balance-sheet?as_of_date=2026-12-02"),
        &Value::Null,
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    let (status, _) = send(
        &router,
        authorised_read("/accounting/trial-balance?as_of_date=2026-02-31"),
        &Value::Null,
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);

    let cash_path = "/records/accounting/cash-flow?start_date=2026-12-01&end_date=2026-12-02";
    let (status, _) = send(
        &router,
        read(cash_path).header("x-user-id", actor),
        &Value::Null,
    )
    .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    let (status, cash) = send(&router, authorised_read(cash_path), &Value::Null).await;
    assert_eq!(status, StatusCode::OK, "{cash}");
    assert_eq!(cash["net_change"], trial["total_debits"]);
    assert_eq!(cash["agrees_with_cash_book"], true);

    let list_path = "/accounting/bank-reconciliation?bank_account=1000&start_date=2026-12-02";
    let (status, reconciliations) = send(&router, authorised_read(list_path), &Value::Null).await;
    assert_eq!(status, StatusCode::OK, "{reconciliations}");
    assert_eq!(reconciliations.as_array().unwrap().len(), 2);
    assert_eq!(reconciliations[0]["created_at"], "2026-12-02T11:00:00");
    assert!(reconciliations[0].get("journal_entries").is_none());
    let latest_path = "/records/accounting/bank-reconciliation/latest/1000";
    let (status, latest) = send(&router, authorised_read(latest_path), &Value::Null).await;
    assert_eq!(status, StatusCode::OK, "{latest}");
    assert_eq!(latest["id"], reconciliations[0]["id"]);
    assert_eq!(latest["journal_entries"][0]["debit"], "50.000000");
    assert!(latest["journal_entries"][0].get("private").is_none());
    assert!(latest.get("reconciled_by").is_none());

    let reconciliation_path = "/accounting/bank-reconciliation";
    let save = |path: &str| {
        Request::post(path)
            .header("x-book-id", book_id)
            .header("idempotency-key", "statement-dec2")
    };
    let statement =
        json!({"bank_account": "1000", "statement_date": "2026-12-02", "statement_balance": "50"});
    let (status, _) = send(
        &router,
        save(reconciliation_path).header("x-user-id", actor),
        &statement,
    )
    .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    let (status, saved) = send(
        &router,
        save(reconciliation_path).header("authorization", bearer.as_str()),
        &statement,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{saved}");
    assert_eq!(saved["book_balance"], "50.000000");
    assert_eq!(saved["statement_balance"], saved["book_balance"]);
    assert_eq!(saved["is_reconciled"], true);
    assert_eq!(saved["journal_entries"][0]["matched_entry_id"], first["id"]);
    assert!(saved.get("user_id").is_none());
    let mut retried_statement = statement.clone();
    retried_statement["statement_balance"] = json!("50.0");
    let (status, retried) = send(
        &router,
        save("/records/accounting/bank-reconciliation").header("authorization", bearer.as_str()),
        &retried_statement,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{retried}");
    assert_eq!(retried, saved);
    retried_statement["statement_balance"] = json!("50.000001");
    let (status, _) = send(
        &router,
        save(reconciliation_path).header("authorization", bearer.as_str()),
        &retried_statement,
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(
        Records::new(graph.as_ref(), store::RECONCILIATION_SECURITY_EVIDENCE)
            .list(&scope, 10)
            .unwrap()
            .len(),
        1
    );
    assert!(Records::new(graph.as_ref(), store::BANK_RECONCILIATION)
        .create(
            &scope,
            &json!({"bank_account_number": "1000", "statement_date": "2026-12-02"})
        )
        .is_err());

    let integrity_path = "/records/accounting/ledger/integrity";
    let (status, _) = send(
        &router,
        read(integrity_path).header("x-user-id", actor),
        &Value::Null,
    )
    .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    let (status, integrity) = send(&router, authorised_read(integrity_path), &Value::Null).await;
    assert_eq!(status, StatusCode::OK, "{integrity}");
    assert_eq!(integrity["entries_checked"], 3);
    assert_eq!(integrity["valid"], true);

    assert_eq!(integrity["checkpoint"]["status"], "unconfigured");
    let candidate_path = "/accounting/ledger/checkpoint-candidate";
    let (status, _) = send(
        &router,
        read(candidate_path).header("x-user-id", actor),
        &Value::Null,
    )
    .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    let (status, candidate) = send(&router, authorised_read(candidate_path), &Value::Null).await;
    assert_eq!(status, StatusCode::OK, "{candidate}");
    assert_eq!(candidate["book_id"], book_id);
    assert_eq!(candidate["prefix"]["entries"], 3);
    assert_eq!(candidate["prefix"]["head_sha256"], integrity["head_hash"]);
    assert!(candidate.get("journal_entries").is_none());

    let checkpoint_signer = SigningKey::from_slice(&[73; 32]).unwrap();
    let checkpoint_key = checkpoint_signer
        .verifying_key()
        .to_public_key_der()
        .unwrap();
    let mut witness = candidate.clone();
    witness["sequence"] = json!(1);
    witness["previous_checkpoint"] = Value::Null;
    witness["issued_at"] = json!(now);
    witness["expires_at"] = json!(now + 250);
    // Pin an earlier prefix so later, legitimately appended entries can still verify.
    witness["prefix"] = json!({"entries": 1, "head_sha256": first["entry_hash"]});
    let configured = |witness: &Value, key: &[u8], checkpoint_signer: &SigningKey| {
        json!({
            "spki_der_base64": STANDARD.encode(key),
            "envelope": sign_document(checkpoint_signer, witness),
            "pin": {"sequence": 1, "digest": common::hash::sha256_hex(witness.to_string().as_bytes())},
            "max_envelope_bytes": 4096,
        })
    };

    trust_config["ledger_checkpoint"] =
        configured(&witness, checkpoint_key.as_bytes(), &checkpoint_signer);
    std::fs::write(&trust_path, trust_config.to_string()).unwrap();
    let (status, anchored) = send(&router, authorised_read(integrity_path), &Value::Null).await;
    assert_eq!(status, StatusCode::OK, "{anchored}");
    assert_eq!(anchored["checkpoint"]["status"], "matched");
    assert_eq!(anchored["checkpoint"]["entries"], 1);
    assert_eq!(anchored["entries_checked"], 3);

    let mut replaced = witness.clone();
    replaced["prefix"]["head_sha256"] = json!(common::hash::sha256_hex(b"replacement chain"));
    trust_config["ledger_checkpoint"] =
        configured(&replaced, checkpoint_key.as_bytes(), &checkpoint_signer);
    std::fs::write(&trust_path, trust_config.to_string()).unwrap();
    let (status, _) = send(&router, authorised_read(integrity_path), &Value::Null).await;
    assert_eq!(status, StatusCode::CONFLICT);

    trust_config["ledger_checkpoint"] = configured(&witness, public.as_bytes(), &signer);
    std::fs::write(&trust_path, trust_config.to_string()).unwrap();
    let (status, _) = send(&router, authorised_read(integrity_path), &Value::Null).await;
    assert_eq!(status, StatusCode::BAD_GATEWAY);
    trust_config["ledger_checkpoint"] =
        configured(&witness, checkpoint_key.as_bytes(), &checkpoint_signer);
    std::fs::write(&trust_path, trust_config.to_string()).unwrap();

    let readiness_path = "/records/accounting/ledger/recovery-readiness";
    let (status, _) = send(
        &router,
        read(readiness_path).header("x-user-id", actor),
        &Value::Null,
    )
    .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    let (status, readiness) = send(&router, authorised_read(readiness_path), &Value::Null).await;
    assert_eq!(status, StatusCode::OK, "{readiness}");
    assert_eq!(readiness["stage"], "live_recovery_preflight");
    assert_eq!(readiness["authority_scope"], "independent_book");
    assert_eq!(
        readiness["checkpoint_digest"],
        anchored["checkpoint"]["digest"]
    );
    assert_eq!(readiness["current_prefix"]["entries"], 3);
    assert_eq!(readiness["mfa_verified"], false);

    let account_ledger = "/records/accounting/ledgers/1000?end_date=2026-12-02";
    let (status, ledger) = send(&router, authorised_read(account_ledger), &Value::Null).await;
    assert_eq!(status, StatusCode::OK, "{ledger}");
    assert_eq!(ledger["end_balance"], "50.000000");
    let activity =
        "/accounting/accounts/1000/period-activity?start_date=2026-12-01&end_date=2026-12-02";
    let (status, activity) = send(&router, authorised_read(activity), &Value::Null).await;
    assert_eq!(status, StatusCode::OK, "{activity}");
    assert_eq!(activity["total_debits"], "50.000000");

    let posting_path = "/accounting/accounts/1000/postings?limit=1";
    let (status, posting) = send(&router, authorised_read(posting_path), &Value::Null).await;
    assert_eq!(status, StatusCode::OK, "{posting}");
    assert_eq!(posting["postings"].as_array().unwrap().len(), 1);
    let after = posting["next_after_id"].as_str().unwrap();
    assert_eq!(posting["postings"][0]["id"], after);
    let next = format!("/records/accounting/accounts/1000/postings?limit=1&after_id={after}");
    let (status, next) = send(&router, authorised_read(&next), &Value::Null).await;
    assert_eq!(status, StatusCode::OK, "{next}");
    assert_ne!(next["postings"][0]["id"], after);
    let wrong = "/accounting/accounts/1000/postings?after_id=outside-the-account";
    let (status, _) = send(&router, authorised_read(wrong), &Value::Null).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    let target_override = "/records/accounting/ledgers/1000?account_number=4000";
    let (status, _) = send(&router, authorised_read(target_override), &Value::Null).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);

    for path in [
        "/backup/unverified/restore",
        "/backups/unverified/restore",
        "/encrypted-backup/backup/unverified/restore",
    ] {
        let request = Request::post(path)
            .header("x-book-id", book_id)
            .header("authorization", bearer.as_str());
        let (status, refusal) = send(&router, request, &json!({})).await;
        assert_eq!(status, StatusCode::CONFLICT, "{refusal}");
    }

    let registrar = |name| {
        book_sync::sync::register_device(
            graph.as_ref(),
            &scope,
            book_id,
            &json!({"device_name": name}),
        )
        .unwrap()
    };
    let original = registrar("lost phone");
    let replacement = registrar("replacement phone");
    let quarantine_body = json!({
        "device_id": original["device_id"],
        "replacement_device_id": replacement["device_id"],
        "reason": "device_lost",
    });
    let quarantine_path = "/accounting/offline-device-quarantines";
    let quarantine_request = |path| {
        Request::post(path)
            .header("x-book-id", book_id)
            .header("idempotency-key", "isolate-lost-phone")
    };
    let (status, _) = send(
        &router,
        quarantine_request(quarantine_path),
        &quarantine_body,
    )
    .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    let mut invalid_replacement = quarantine_body.clone();
    invalid_replacement["replacement_device_id"] = original["device_id"].clone();
    let (status, _) = send(
        &router,
        quarantine_request(quarantine_path).header("authorization", bearer.as_str()),
        &invalid_replacement,
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    let (status, receipt) = send(
        &router,
        quarantine_request(quarantine_path).header("authorization", bearer.as_str()),
        &quarantine_body,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{receipt}");
    assert_eq!(receipt["status"], "quarantined");
    assert_eq!(receipt["replacement_device_id"], replacement["device_id"]);
    let (status, replay) = send(
        &router,
        quarantine_request("/records/accounting/offline-device-quarantines")
            .header("authorization", bearer.as_str()),
        &quarantine_body,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{replay}");
    assert_eq!(replay, receipt);
    let mut altered = quarantine_body.clone();
    altered["reason"] = json!("device_compromised");
    let (status, _) = send(
        &router,
        quarantine_request(quarantine_path).header("authorization", bearer.as_str()),
        &altered,
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    let push = |registration: &Value| {
        book_sync::sync::push_entries(
            graph.as_ref(),
            &scope,
            book_id,
            &json!({
                "device_id": registration["device_id"],
                "entries": [{"entry_id":"new-encrypted-entry","payload":"fixture ciphertext"}],
            }),
        )
    };
    assert!(matches!(
        push(&original),
        Err(store::StoreError::Forbidden(_))
    ));
    let entries = store::shared::SharedRecords::new(graph.as_ref(), book_sync::sync::ENTRY);
    assert!(matches!(
        entries.create(
            book_id,
            &json!({
                "id": "stale-inflight-entry", "device_id": original["device_id"],
                "author_user_id": actor, "entry_id": "stale-inflight-entry",
            })
        ),
        Err(store::StoreError::Forbidden(_))
    ));
    assert_eq!(push(&replacement).unwrap()["accepted"], 1);
    let evidence = Records::new(graph.as_ref(), store::DEVICE_QUARANTINE_EVIDENCE);
    assert_eq!(evidence.list(&scope, 2).unwrap().len(), 1);

    let mut changed = body;
    changed["lines"][0]["debit"] = json!("51");
    changed["lines"][1]["credit"] = json!("51");
    let (status, _) = send(
        &router,
        request().header("authorization", format!("Bearer {token}")),
        &changed,
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    let (status, sessions) = send(
        &router,
        Request::get("/identity/sessions").header("authorization", format!("Bearer {token}")),
        &Value::Null,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{sessions}");
    let session_id = sessions["sessions"][0]["session_id"].as_str().unwrap();
    let (status, revoked) = send(
        &router,
        Request::delete(format!("/identity/sessions/{session_id}"))
            .header("authorization", format!("Bearer {token}")),
        &Value::Null,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{revoked}");
    let (status, _) = send(
        &router,
        quarantine_request(quarantine_path).header("authorization", bearer.as_str()),
        &quarantine_body,
    )
    .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    let (status, _) = send(&router, authorised_read(readiness_path), &Value::Null).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    let (status, _) = send(&router, authorised_read(integrity_path), &Value::Null).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    let (status, _) = send(&router, authorised_read(posting_path), &Value::Null).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    let (status, _) = send(
        &router,
        save(reconciliation_path).header("authorization", bearer.as_str()),
        &statement,
    )
    .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    let (status, _) = send(&router, authorised_read(&detail_path), &Value::Null).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    let (status, _) = send(&router, authorised_read(trial_path), &Value::Null).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    let (status, _) = send(&router, authorised_read(latest_path), &Value::Null).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    let (status, _) = send(
        &router,
        request().header("authorization", format!("Bearer {token}")),
        &changed,
    )
    .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    assert_eq!(
        Records::new(graph.as_ref(), JOURNAL_ENTRY)
            .list(&scope, 5)
            .unwrap()
            .len(),
        3
    );

    for (name, prior) in [
        ("VIMBAI_JOURNAL_TRUST_DIRECTORY", old_trust),
        ("VIMBAI_JWT_SECRET", old_secret),
    ] {
        match prior {
            Some(value) => std::env::set_var(name, value),
            None => std::env::remove_var(name),
        }
    }
    std::fs::remove_dir_all(directory).unwrap();
}

#[test]
fn reviewed_journal_approval_is_bound_and_consumed_once() {
    use base64::engine::general_purpose::STANDARD;
    use security_services::transaction_security::commit::evidence_contract::JOURNAL_APPROVAL_KIND;

    let graph = SqliteGraph::in_memory().unwrap();
    let scope = BookScope::new("actor", "book");
    let publisher = SigningKey::from_slice(&[66; 32]).unwrap();
    let workflow = SigningKey::from_slice(&[67; 32]).unwrap();
    let public = publisher.verifying_key().to_public_key_der().unwrap();
    let workflow_public = workflow.verifying_key().to_public_key_der().unwrap();
    let now = common::clock::unix_seconds().unwrap();
    let authentication = AuthenticationEvidence::from_verified_identity(
        Actor::from_identity("actor".into()).unwrap(),
        Provenance::LocalAuthentication,
        now as i64,
        now as i64 + 300,
    )
    .unwrap();
    let book = Book::from_tenancy(
        scope.clone(),
        "book",
        Organisation::from_tenancy(None).unwrap(),
    )
    .unwrap();
    let context =
        SecurityContext::from_admission(authentication, book, None, None, now as i64).unwrap();
    let repository = AuthorityRepository::for_configured_book(
        &graph,
        "book",
        public.as_bytes(),
        SnapshotBudget {
            envelope_bytes: NonZeroUsize::new(20_000).unwrap(),
            records: NonZeroUsize::new(64).unwrap(),
        },
    );
    let base: Value = serde_json::from_str(&envelope(&publisher, now, None, false)).unwrap();
    let mut policy: Value = serde_json::from_str(base["payload"].as_str().unwrap()).unwrap();
    let mut reviewer = policy["roles"][0].clone();
    reviewer["id"] = json!("reviewer-role");
    reviewer["name"] = json!("reviewer");
    reviewer["permissions"] = json!(["journal:approve"]);
    policy["roles"].as_array_mut().unwrap().push(reviewer);
    for (id, person) in [("assigned-a", "reviewer-a"), ("assigned-b", "reviewer-b")] {
        policy["role_assignments"]
            .as_array_mut()
            .unwrap()
            .push(json!({
                "id": id, "user_id": person, "organization_id": "vimbai.book:book",
                "role_id": "reviewer-role", "assigned_at_micros": 0, "assigned_by": "actor",
                "expires_at_micros": 0,
            }));
    }
    policy["attribute_rules"] = json!([{
        "id": "review", "organization_id": "vimbai.book:book", "resource_type": "journal",
        "name": "review", "description": "", "condition_field": "amount",
        "condition_operator": ">", "condition_value": "0",
        "effect": "require_approval", "message": "", "enabled": true, "priority": 0, "action": "post",
    }]);
    policy["attribute_rules"]
        .as_array_mut()
        .unwrap()
        .push(posting_warning("vimbai.book:book", "0"));
    policy["journal_approval"] = json!({
        "spki_der_base64": STANDARD.encode(workflow_public.as_bytes()), "required_reviewers": 2,
        "max_validity_seconds": 180, "envelope_bytes": 3000,
    });
    let signed_authority = sign_document(&publisher, &policy);
    let revision = repository
        .activate(&context, None, &signed_authority)
        .unwrap();
    let authority = repository.load_pinned(&context, &revision).unwrap();
    for (number, name, classification, side) in [
        ("1000", "Cash", "asset", "debit"),
        ("4000", "Sales", "revenue", "credit"),
    ] {
        accounting::ledger_book::create_account(&graph, &scope, &json!({
            "account_number": number, "name": name, "account_type": classification, "normal_balance": side,
        })).unwrap();
    }
    let command = json!({
        "entry_date": "2026-12-02", "status": "posted", "source_module": "Manual",
        "lines": [{"account_number": "1000", "debit": "50"}, {"account_number": "4000", "credit": "50"}],
    });
    let budget = EvaluationBudget {
        rules: NonZeroUsize::new(20).unwrap(),
        decimal_digits: NonZeroUsize::new(40).unwrap(),
    };
    let post = |payload: &Value, key: &str| {
        vimbai_api::accounting_book::post_protected_journal(
            &graph, &context, &authority, payload, key, budget,
        )
    };
    use store::journal_security::JournalSecurityGuard;
    use workflow::protected_journal::{self, ReviewBinding};

    let challenge = require_warning_challenge(post(&command, "one").unwrap_err());
    let mut command = command;
    command["security_warning_acknowledgement"] = json!(challenge);
    let expires_at = now + 120;
    let envelope_digest = common::hash::sha256_hex(signed_authority.as_bytes());
    let command_sha256 = common::hash::sha256_hex(&serde_json::to_vec(&command).unwrap());
    let binding = ReviewBinding {
        authority_revision: revision.clone(),
        command_sha256: command_sha256.clone(),
        operation_key_sha256: common::hash::sha256_hex(b"one"),
        expires_at,
    };
    let guard_for = |scope: &BookScope, key: &str| {
        let checked_at = common::clock::unix_microseconds().unwrap();
        JournalSecurityGuard::from_authorised_command(
            scope,
            &revision,
            &envelope_digest,
            &command_sha256,
            checked_at,
            i64::try_from(expires_at).unwrap() * 1_000_000,
            key,
        )
        .unwrap()
    };
    let guard = guard_for(&scope, "one");
    let roster = ["reviewer-a".to_owned(), "reviewer-b".to_owned()];
    let review = protected_journal::start(&graph, &scope, &binding, &roster, &guard).unwrap();
    let repeated = protected_journal::start(&graph, &scope, &binding, &roster, &guard).unwrap();
    assert_eq!(review.id, repeated.id);
    assert!(protected_journal::approve(&graph, &scope, &review, &guard).is_err());
    assert!(protected_journal::approved_at(&graph, &scope, &review, &guard).is_err());
    let reviewer_a = BookScope::new("reviewer-a", "book");
    let reviewer_b = BookScope::new("reviewer-b", "book");
    let guard_a = guard_for(&reviewer_a, "one");
    let guard_b = guard_for(&reviewer_b, "one");
    let wrong_operation = guard_for(&reviewer_a, "another-operation");
    assert!(protected_journal::approve(&graph, &reviewer_a, &review, &wrong_operation).is_err());
    protected_journal::approve(&graph, &reviewer_a, &review, &guard_a).unwrap();
    protected_journal::approve(&graph, &reviewer_a, &review, &guard_a).unwrap();
    assert!(protected_journal::approved_at(&graph, &scope, &review, &guard).is_err());
    protected_journal::approve(&graph, &reviewer_b, &review, &guard_b).unwrap();
    let approved_at = protected_journal::approved_at(&graph, &scope, &review, &guard).unwrap();
    assert!((now..expires_at).contains(&approved_at));

    let approve = |key: &str, reviewers: &[&str], payload: &Value| {
        let mut reviewed = payload.clone();
        reviewed["security_approval"] = json!(sign_document(
            &workflow,
            &json!({
                "kind": JOURNAL_APPROVAL_KIND, "approval_id": "workflow-review-one",
                "book_id": "book", "organisation_id": null, "maker_id": "actor", "reviewers": reviewers,
                "operation": "journal:post", "operation_key_sha256": common::hash::sha256_hex(key.as_bytes()),
                "authority_revision": revision, "command_sha256": common::hash::sha256_hex(&serde_json::to_vec(payload).unwrap()),
                "approved_at": now, "expires_at": now + 120,
            })
        ));
        reviewed
    };
    assert!(matches!(
        post(&command, "one"),
        Err(StoreError::Forbidden(_))
    ));
    assert!(post(
        &approve("one", &["reviewer-a", "reviewer-a"], &command),
        "one"
    )
    .is_err());
    assert!(post(&approve("one", &["actor", "reviewer-a"], &command), "one").is_err());
    assert!(post(
        &approve("one", &["reviewer-a", "outsider"], &command),
        "one"
    )
    .is_err());
    let approved = approve("one", &["reviewer-a", "reviewer-b"], &command);
    let mut altered = approved.clone();
    altered["description"] = json!("different command");
    assert!(post(&altered, "one").is_err());
    let entry = post(&approved, "one").unwrap();
    assert_eq!(post(&approved, "one").unwrap()["id"], entry["id"]);
    let new_challenge = require_warning_challenge(post(&command, "two").unwrap_err());
    let mut duplicate_command = command.clone();
    duplicate_command["security_warning_acknowledgement"] = json!(new_challenge);
    let duplicate = approve("two", &["reviewer-a", "reviewer-b"], &duplicate_command);
    assert!(matches!(
        post(&duplicate, "two"),
        Err(StoreError::Conflict(_))
    ));
    for kind in [
        JOURNAL_ENTRY,
        JOURNAL_SECURITY_EVIDENCE,
        JOURNAL_APPROVAL_CONSUMPTION,
    ] {
        assert_eq!(
            Records::new(&graph, kind).list(&scope, 10).unwrap().len(),
            1
        );
    }
}
