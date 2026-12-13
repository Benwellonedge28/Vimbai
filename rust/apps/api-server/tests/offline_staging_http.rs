#![cfg(unix)]
#![forbid(unsafe_code)]

use std::{
    fs::{DirBuilder, OpenOptions},
    io::Write,
    num::NonZeroUsize,
    os::unix::fs::{DirBuilderExt, OpenOptionsExt},
};

use axum::{
    body::{to_bytes, Body},
    http::{Request, StatusCode},
    Router,
};
use base64::{
    engine::general_purpose::{STANDARD, URL_SAFE_NO_PAD},
    Engine as _,
};
use p256::{
    ecdsa::{signature::Signer, Signature, SigningKey},
    pkcs8::{EncodePrivateKey, EncodePublicKey},
};
use security_services::{
    context::{
        actor::Actor, authentication_evidence::AuthenticationEvidence, book::Book,
        builder::SecurityContext, organisation::Organisation, provenance::Provenance,
    },
    cryptographic_policy::domain_separation::DocumentPurpose,
    policies::{registry::SnapshotBudget, repositories::AuthorityRepository},
};
use serde_json::{json, Value};
use store::{
    journal_security::security_authority_head_id, BookScope, Records, JOURNAL_ENTRY,
    OFFLINE_JOURNAL_PENDING,
};
use tower::ServiceExt;

fn key_id(key: &SigningKey) -> String {
    common::hash::sha256_hex(key.verifying_key().to_encoded_point(true).as_bytes())
}

fn signed(key: &SigningKey, document: &Value) -> (String, String) {
    let payload = document.to_string();
    let signature: Signature = key.sign(payload.as_bytes());
    let signature = signature.normalize_s().unwrap_or(signature);
    let digest = common::hash::sha256_hex(payload.as_bytes());
    (
        json!({
            "algorithm": "ES256", "key_id": key_id(key), "payload": payload,
            "signature": URL_SAFE_NO_PAD.encode(signature.to_bytes()),
        })
        .to_string(),
        digest,
    )
}

async fn send(
    router: &Router,
    request: axum::http::request::Builder,
    body: &Value,
) -> (StatusCode, Value) {
    let request = request
        .header("content-type", "application/json")
        .body(Body::from(body.to_string()))
        .unwrap();
    let response = router.clone().oneshot(request).await.unwrap();
    let status = response.status();
    let bytes = to_bytes(response.into_body(), 1_000_000).await.unwrap();
    (
        status,
        serde_json::from_slice(&bytes).unwrap_or(Value::Null),
    )
}

#[tokio::test]
async fn stages_only_on_the_configured_loopback_runtime_with_active_keys() {
    let directory = std::env::temp_dir().join(common::ids::service_id());
    DirBuilder::new().mode(0o700).create(&directory).unwrap();
    std::env::set_var("VIMBAI_STORE_FILE", directory.join("device.db"));
    std::env::set_var("VIMBAI_JWT_SECRET", common::ids::service_id());
    std::env::set_var("VIMBAI_JOURNAL_TRUST_DIRECTORY", &directory);
    std::env::set_var("VIMBAI_OFFLINE_STAGING_DIRECTORY", &directory);
    std::env::set_var("VIMBAI_OFFLINE_STAGING_CONFIG_BYTES", "32768");
    std::env::set_var("VIMBAI_OFFLINE_CONFIRMATION_DIRECTORY", &directory);
    std::env::set_var("VIMBAI_OFFLINE_CONFIRMATION_CONFIG_BYTES", "32768");
    assert!(vimbai_api::authoritative_router(false).is_err());

    assert!(vimbai_api::local_router(false).is_err());
    let router = vimbai_api::local_router(true).unwrap();
    let graph = vimbai_api::records::from_env().unwrap();
    let (status, user) = send(
        &router,
        Request::post("/identity/users/register"),
        &json!({
            "username": "clerk", "password": "independent test passphrase", "email": "clerk@example.com",
            "first_name": "Local", "last_name": "Clerk",
        }),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{user}");
    let (status, login) = send(
        &router,
        Request::post("/identity/users/login"),
        &json!({
            "username": "clerk", "password": "independent test passphrase",
        }),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{login}");
    let token = format!("Bearer {}", login["access_token"].as_str().unwrap());
    let actor = user["id"].as_str().unwrap();
    let created =
        book_sync::sync::default_book(graph.as_ref(), &BookScope::new(actor, ""), &json!({}))
            .unwrap();
    let book_id = created["book"]["id"].as_str().unwrap();
    let scope = BookScope::new(actor, book_id);
    let device_record = book_sync::sync::register_device(
        graph.as_ref(),
        &scope,
        book_id,
        &json!({"device_name": "test replica"}),
    )
    .unwrap();
    let device_id = device_record["device_id"].as_str().unwrap();

    let now = common::clock::unix_seconds().unwrap();
    let publisher = SigningKey::from_slice(&[75; 32]).unwrap();
    let issuer = SigningKey::from_slice(&[76; 32]).unwrap();
    let device = SigningKey::from_slice(&[77; 32]).unwrap();
    let receipt_key = SigningKey::from_slice(&[79; 32]).unwrap();
    let publisher_spki = publisher.verifying_key().to_public_key_der().unwrap();
    let auth = AuthenticationEvidence::from_verified_identity(
        Actor::from_identity(actor.to_owned()).unwrap(),
        Provenance::LocalAuthentication,
        now as i64,
        (now + 300) as i64,
    )
    .unwrap();
    let book = Book::from_tenancy(
        scope.clone(),
        book_id,
        Organisation::from_tenancy(None).unwrap(),
    )
    .unwrap();
    let context = SecurityContext::from_admission(auth, book, None, None, now as i64).unwrap();
    let namespace = format!("vimbai.book:{book_id}");
    let policy = json!({
        "kind": DocumentPurpose::BookPublication.kind(),
        "book_id": book_id, "organisation_id": null, "publisher_id": actor,
        "previous_revision": null, "effective_at": now, "expires_at": now + 300,
        "roles": [{
            "id": "poster", "organization_id": namespace, "name": "poster", "description": "",
            "permissions": ["journal:post"], "denies": [], "inherits": [], "created_at_micros": 0, "builtin": false,
        }],
        "role_assignments": [{
            "id": "assigned", "user_id": actor, "organization_id": namespace, "role_id": "poster",
            "assigned_at_micros": 0, "assigned_by": actor, "expires_at_micros": 0,
        }],
        "attribute_default": "allow", "attribute_rules": [],
        "book_rules": [{"resource_type": "journal", "action": "post", "deny": false, "any_of_roles": [],
            "verified_addresses": [], "require_mfa": false, "require_device": false}],
    });
    let repository = AuthorityRepository::for_configured_book(
        graph.as_ref(),
        book_id,
        publisher_spki.as_bytes(),
        SnapshotBudget {
            envelope_bytes: NonZeroUsize::new(20000).unwrap(),
            records: NonZeroUsize::new(64).unwrap(),
        },
    );
    let revision = repository
        .activate(&context, None, &signed(&publisher, &policy).0)
        .unwrap();
    let address = security_authority_head_id(book_id);
    std::fs::write(directory.join(format!("{address}.json")), json!({
        "book_id": book_id, "organisation_id": null, "revision": revision,
        "keys": [{
            "spki_der_base64": STANDARD.encode(publisher_spki.as_bytes()),
            "not_before": now, "publish_until": now + 300, "verify_until": now + 600,
        }],
        "authority_envelope_bytes": 20000, "authority_records": 64, "evaluation_rules": 20, "decimal_digits": 40,
    }).to_string()).unwrap();
    let public_config = |key: &SigningKey| {
        json!({
            "spki_der_base64": STANDARD.encode(key.verifying_key().to_public_key_der().unwrap().as_bytes()),
            "not_before": now, "verify_until": now + 300,
        })
    };
    let epoch = common::hash::sha256_hex(b"initial-device-epoch");
    let storage_key_id = "book-storage-key";
    let mut config = json!({
        "book_id": book_id, "organisation_id": null, "storage_key_id": storage_key_id, "issuer": public_config(&issuer),
        "devices": {(device_id): {
            "actor_id": actor, "revocation_epoch": epoch, "verification": public_config(&device),
        }},
        "receipt_verification": public_config(&receipt_key), "receipt_bytes": 4500,
        "minimum_time": now, "clock_uncertainty_seconds": 1, "maximum_lease_seconds": 250, "maximum_commands": 10,
        "lease_bytes": 4500, "submission_bytes": 6000, "command_bytes": 3500, "operations": ["journal:post"],
    });
    let path = directory.join(format!("{address}.replica.json"));
    std::fs::write(&path, config.to_string()).unwrap();
    let key_address = common::hash::sha256_hex(storage_key_id.as_bytes());
    OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(directory.join(format!("{address}.{key_address}.key")))
        .unwrap()
        .write_all(&[78; 32])
        .unwrap();

    let receipt_path = directory.join(format!("{address}.{}.receipt.pk8", key_id(&receipt_key)));
    let receipt_der = receipt_key.to_pkcs8_der().unwrap();
    OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(receipt_path)
        .unwrap()
        .write_all(receipt_der.as_bytes())
        .unwrap();
    let (lease, lease_digest) = signed(
        &issuer,
        &json!({
            "kind": DocumentPurpose::OfflineLease.kind(),
            "scope": {"book_id": book_id, "organisation_id": null, "actor_id": actor,
                "device_id": device_id, "operations": ["journal:post"]},
            "device_key_id": key_id(&device),
            "policy_revision": revision, "revocation_epoch": epoch,
            "starts_at": now, "expires_at": now + 120, "maximum_sequence": 5,
        }),
    );
    for (number, name, account_type, normal_balance) in [
        ("1000", "Cash", "asset", "debit"),
        ("4000", "Sales", "revenue", "credit"),
    ] {
        accounting::ledger_book::create_account(graph.as_ref(), &scope, &json!({
            "account_number": number, "name": name, "account_type": account_type, "normal_balance": normal_balance,
        })).unwrap();
    }
    let signed_posting = |sequence, predecessor, amount: &str| {
        let command = json!({
            "entry_date": "2026-12-01", "description": "private-offline-command",
            "lines": [
                {"account_number": "1000", "debit": amount}, {"account_number": "4000", "credit": amount},
            ],
        });
        signed(
            &device,
            &json!({
                "kind": DocumentPurpose::OfflineJournalSubmission.kind(), "lease_digest": lease_digest,
                "device_id": device_id, "sequence": sequence, "previous_submission": predecessor,
                "operation": "journal:post", "command": command.to_string(), "recorded_at": now,
            }),
        )
    };
    let (submission, first_digest) = signed_posting(1, None, "25.000001");
    let request_body = json!({"lease": lease, "device_id": device_id, "submission": submission});
    let request =
        || Request::post("/accounting/offline-journal-submissions").header("x-book-id", book_id);
    assert_eq!(
        send(&router, request(), &request_body).await.0,
        StatusCode::UNAUTHORIZED
    );
    let authorise = || request().header("authorization", token.as_str());
    let (invalid_amount, _) = signed_posting(1, None, "25.0000001");
    let mut invalid = request_body.clone();
    invalid["submission"] = json!(invalid_amount);
    assert_eq!(
        send(&router, authorise(), &invalid).await.0,
        StatusCode::UNPROCESSABLE_ENTITY
    );
    assert!(Records::new(graph.as_ref(), OFFLINE_JOURNAL_PENDING)
        .list(&scope, 5)
        .unwrap()
        .is_empty());
    let (status, first) = send(&router, authorise(), &request_body).await;
    assert_eq!(status, StatusCode::ACCEPTED, "{first}");
    assert_eq!(first["status"], "provisional");
    let (status, replay) = send(&router, authorise(), &request_body).await;
    assert_eq!(status, StatusCode::ACCEPTED, "{replay}");
    assert_eq!(replay["id"], first["id"]);
    assert_eq!(replay["replayed"], true);

    let pending = Records::new(graph.as_ref(), OFFLINE_JOURNAL_PENDING)
        .list(&scope, 5)
        .unwrap();
    assert_eq!(pending.len(), 1);
    assert!(!pending[0]["sealed"]
        .as_str()
        .unwrap()
        .contains("private-offline-command"));
    assert!(Records::new(graph.as_ref(), JOURNAL_ENTRY)
        .list(&scope, 5)
        .unwrap()
        .is_empty());

    let outbox =
        || Request::post("/accounting/offline-journal-outbox").header("x-book-id", book_id);
    let outbox_request = json!({"device_id": device_id, "lease_digest": lease_digest});
    assert_eq!(
        send(&router, outbox(), &outbox_request).await.0,
        StatusCode::UNAUTHORIZED
    );
    let release = outbox()
        .header("authorization", token.as_str())
        .header("content-type", "application/json")
        .body(Body::from(outbox_request.to_string()))
        .unwrap();
    let delivered = router.clone().oneshot(release).await.unwrap();
    assert_eq!(delivered.status(), StatusCode::OK);
    assert_eq!(delivered.headers()["cache-control"], "no-store");
    let bytes = to_bytes(delivered.into_body(), 1_000_000).await.unwrap();
    let resume: Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(resume["id"], first["id"]);
    assert_eq!(resume["lease"], request_body["lease"]);
    assert_eq!(resume["submission"], request_body["submission"]);

    let authority_router = vimbai_api::authoritative_router(true).unwrap();
    let confirmation =
        || Request::post("/accounting/offline-journal-confirmations").header("x-book-id", book_id);
    let connected = || confirmation().header("authorization", token.as_str());
    assert_eq!(
        send(&router, connected(), &request_body).await.0,
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        send(&authority_router, confirmation(), &request_body)
            .await
            .0,
        StatusCode::UNAUTHORIZED
    );
    let (gap, _) = signed_posting(3, Some(first_digest.as_str()), "17");
    let mut gap_request = request_body.clone();
    gap_request["submission"] = json!(gap);
    assert_eq!(
        send(&authority_router, connected(), &gap_request).await.0,
        StatusCode::CONFLICT
    );
    assert!(Records::new(graph.as_ref(), JOURNAL_ENTRY)
        .list(&scope, 5)
        .unwrap()
        .is_empty());

    let mut unknown_envelope: Value =
        serde_json::from_str(request_body["submission"].as_str().unwrap()).unwrap();
    unknown_envelope["fallback"] = json!(true);
    let mut invalid = request_body.clone();
    invalid["submission"] = json!(unknown_envelope.to_string());
    assert_eq!(
        send(&authority_router, connected(), &invalid).await.0,
        StatusCode::UNPROCESSABLE_ENTITY
    );
    unknown_envelope.as_object_mut().unwrap().remove("fallback");
    unknown_envelope["algorithm"] = json!("none");
    invalid["submission"] = json!(unknown_envelope.to_string());
    assert_eq!(
        send(&authority_router, connected(), &invalid).await.0,
        StatusCode::UNPROCESSABLE_ENTITY
    );

    let (externally_retained, _) = signed(
        &receipt_key,
        &json!({
            "kind": DocumentPurpose::OfflineJournalReceipt.kind(),
            "id": store::offline_confirmation::receipt_id(&scope, device_id, &lease_digest, 1),
            "book_id": book_id, "organisation_id": null, "actor_id": actor,
            "device_id": device_id, "lease_digest": lease_digest, "sequence": 1,
            "submission_digest": first_digest, "journal_id": "journal-from-prior-store",
            "journal_hash": common::hash::sha256_hex(b"retained posting"),
            "committed_at_micros": now * 1_000_000,
        }),
    );
    let set_retained = |config: &mut Value, raw: &str| {
        config["devices"][device_id]["retained_confirmations"] =
            json!({(lease_digest.as_str()): raw});
        std::fs::write(&path, config.to_string()).unwrap();
    };
    set_retained(&mut config, &externally_retained);
    let (status, refusal) = send(&authority_router, connected(), &request_body).await;
    assert_eq!(status, StatusCode::CONFLICT, "{refusal}");
    assert_eq!(
        refusal["error"],
        "security.sync.retained_confirmation_mismatch"
    );
    assert!(Records::new(graph.as_ref(), JOURNAL_ENTRY)
        .list(&scope, 5)
        .unwrap()
        .is_empty());
    config["devices"][device_id]
        .as_object_mut()
        .unwrap()
        .remove("retained_confirmations");
    std::fs::write(&path, config.to_string()).unwrap();

    let (status, first_confirmation) = send(&authority_router, connected(), &request_body).await;
    assert_eq!(status, StatusCode::OK, "{first_confirmation}");
    assert_eq!(first_confirmation["status"], "confirmed");
    assert_eq!(
        first_confirmation["receipt"]["submission_digest"],
        first_digest
    );
    let retained = first_confirmation["signed_receipt"].to_string();
    set_retained(&mut config, &retained);
    let (status, retry) = send(&authority_router, connected(), &request_body).await;
    assert_eq!(status, StatusCode::OK, "{retry}");
    assert_eq!(retry, first_confirmation);

    let (fork, _) = signed_posting(1, None, "29");
    let mut fork_request = request_body.clone();
    fork_request["submission"] = json!(fork);
    assert_eq!(
        send(&authority_router, connected(), &fork_request).await.0,
        StatusCode::CONFLICT
    );

    let (second, _) = signed_posting(2, Some(first_digest.as_str()), "31.000002");
    let mut second_request = request_body.clone();
    second_request["submission"] = json!(second);
    let mut inconsistent: Value = serde_json::from_str(
        first_confirmation["signed_receipt"]["payload"]
            .as_str()
            .unwrap(),
    )
    .unwrap();
    inconsistent["journal_hash"] = json!(common::hash::sha256_hex(b"different posting"));
    let (inconsistent, _) = signed(&receipt_key, &inconsistent);
    set_retained(&mut config, &inconsistent);
    let (status, refusal) = send(&authority_router, connected(), &second_request).await;
    assert_eq!(status, StatusCode::CONFLICT, "{refusal}");
    assert_eq!(
        refusal["error"],
        "security.sync.retained_confirmation_mismatch"
    );
    assert_eq!(
        Records::new(graph.as_ref(), JOURNAL_ENTRY)
            .list(&scope, 5)
            .unwrap()
            .len(),
        1
    );
    set_retained(&mut config, &retained);

    let (status, second_confirmation) = send(&authority_router, connected(), &second_request).await;
    assert_eq!(status, StatusCode::OK, "{second_confirmation}");
    assert_ne!(
        second_confirmation["receipt"]["journal_id"],
        first_confirmation["receipt"]["journal_id"]
    );
    let (status, historic) = send(&authority_router, connected(), &request_body).await;
    assert_eq!(status, StatusCode::OK, "{historic}");
    assert_eq!(historic, first_confirmation);
    assert_eq!(
        Records::new(graph.as_ref(), JOURNAL_ENTRY)
            .list(&scope, 5)
            .unwrap()
            .len(),
        2
    );
    assert_eq!(
        Records::new(graph.as_ref(), store::OFFLINE_CONFIRMATION)
            .list(&scope, 5)
            .unwrap()
            .len(),
        2
    );

    let accept = || {
        Request::post("/accounting/offline-journal-receipts")
            .header("x-book-id", book_id)
            .header("authorization", token.as_str())
    };
    let mut damaged = first_confirmation["signed_receipt"].clone();
    damaged["payload"] = json!(damaged["payload"]
        .as_str()
        .unwrap()
        .replace("offline-journal-receipt", "unknown-receipt"));
    let (status, _) = send(
        &router,
        accept(),
        &json!({"device_id": device_id, "receipt": damaged}),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    let replica = Records::new(graph.as_ref(), OFFLINE_JOURNAL_PENDING);
    assert_eq!(
        replica.get(&scope, first["id"].as_str().unwrap()).unwrap()["status"],
        "provisional"
    );
    let signed_receipt =
        json!({"device_id": device_id, "receipt": first_confirmation["signed_receipt"]});
    let (status, applied) = send(&router, accept(), &signed_receipt).await;
    assert_eq!(status, StatusCode::OK, "{applied}");
    assert_eq!(applied["status"], "confirmed");
    assert_eq!(applied["replayed"], false);
    let (status, applied_again) = send(&router, accept(), &signed_receipt).await;
    assert_eq!(status, StatusCode::OK, "{applied_again}");
    assert_eq!(applied_again["id"], applied["id"]);
    assert_eq!(applied_again["replayed"], true);
    assert_eq!(
        replica.get(&scope, first["id"].as_str().unwrap()).unwrap()["status"],
        "confirmed"
    );

    assert_eq!(
        send(
            &router,
            outbox().header("authorization", token.as_str()),
            &outbox_request
        )
        .await
        .0,
        StatusCode::NO_CONTENT
    );
    let missing_local =
        json!({"device_id": device_id, "receipt": second_confirmation["signed_receipt"]});
    assert_eq!(
        send(&router, accept(), &missing_local).await.0,
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        Records::new(graph.as_ref(), store::OFFLINE_REPLICA_RECEIPT)
            .list(&scope, 5)
            .unwrap()
            .len(),
        1
    );
    assert_eq!(
        Records::new(graph.as_ref(), JOURNAL_ENTRY)
            .list(&scope, 5)
            .unwrap()
            .len(),
        2
    );

    config["devices"][device_id]["verification"]["revoked_at"] = json!(now);
    std::fs::write(&path, config.to_string()).unwrap();
    assert_eq!(
        send(&router, authorise(), &request_body).await.0,
        StatusCode::FORBIDDEN
    );
    let hosted = vimbai_api::routed(Some(graph));
    assert_eq!(
        send(&hosted, authorise(), &request_body).await.0,
        StatusCode::NOT_FOUND
    );
    drop(router);
    drop(authority_router);
    drop(hosted);
    std::fs::remove_dir_all(directory).unwrap();
}
