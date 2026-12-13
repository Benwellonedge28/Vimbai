#![forbid(unsafe_code)]

use std::num::NonZeroUsize;

use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine as _};
use p256::{
    ecdsa::{signature::Signer, Signature, SigningKey},
    pkcs8::EncodePublicKey,
};
use serde_json::{json, Value};
use vimbai_common::hash::sha256_hex;
use vimbai_service_security::access_evidence::{
    export::{evidence_bundle::ApprovalEvidenceBundle, verification::verify_bundle},
    identifiers::ApprovalScope,
};

fn bundle(signer: &SigningKey, reviewers: Value) -> ApprovalEvidenceBundle {
    let previous = json!({"id": "policy", "revision": "before", "resource": "ledger"});
    let digest = sha256_hex(b"exact proposal");
    let document = json!({
        "kind": "vimbai.book-policy-approval.v1",
        "book_id": "book", "policy_id": "policy", "archive_id": "archive",
        "previous_revision": "before", "revision": "after",
        "previous_policy_sha256": sha256_hex(previous.to_string().as_bytes()),
        "policy": {"id": "policy", "revision": "after"},
        "proposal_id": "proposal", "proposal_digest": digest,
        "proposed_by": "maker", "approved_by": "checker",
        "reviewers": reviewers, "quorum": 2, "expires_at": 200,
        "recorded_at": "signed-recording-time",
    });
    let payload = document.to_string();
    let signature: Signature = signer.sign(payload.as_bytes());
    let signature = signature.normalize_s().unwrap_or(signature);
    let envelope = json!({
        "algorithm": "ES256",
        "key_id": sha256_hex(signer.verifying_key().to_encoded_point(true).as_bytes()),
        "payload": payload, "signature": URL_SAFE_NO_PAD.encode(signature.to_bytes()),
    });
    let export = json!({
        "archived_revision": {
            "id": "archive", "policy_id": "policy", "revision": "before", "successor": "after",
            "archived_by": "checker", "archived_at": "signed-recording-time", "policy": previous,
            "approval": {
                "proposal_id": "proposal", "digest": digest, "proposed_by": "maker",
                "approved_by": "checker", "reviewers": reviewers, "quorum": 2, "expires_at": 200,
                "receipt": envelope,
            }
        }
    });
    ApprovalEvidenceBundle::from_json(&export.to_string(), NonZeroUsize::new(10_000).unwrap())
        .unwrap()
}

#[test]
fn signed_evidence_requires_the_expected_book_and_a_distinct_quorum() {
    let signer = SigningKey::from_slice(&[35; 32]).unwrap();
    let public = signer.verifying_key().to_public_key_der().unwrap();
    let expected = || ApprovalScope {
        book_id: "book",
        policy_id: "policy",
        archive_id: "archive",
    };
    let valid = bundle(&signer, json!(["checker", "reviewer"]));
    assert!(verify_bundle(&valid, expected(), public.as_bytes()).is_ok());
    let wrong_scope = ApprovalScope {
        book_id: "other-book",
        ..expected()
    };
    assert!(verify_bundle(&valid, wrong_scope, public.as_bytes()).is_err());
    let duplicate = bundle(&signer, json!(["checker", "checker"]));
    assert!(verify_bundle(&duplicate, expected(), public.as_bytes()).is_err());
}

#[test]
fn native_attempts_cannot_be_rewritten_and_digest_detects_a_changed_import() {
    use vimbai_common::clock::unix_seconds;
    use vimbai_service_security::{
        access_evidence::queries::attempt_evidence,
        context::{
            actor::Actor, authentication_evidence::AuthenticationEvidence, book::Book,
            builder::SecurityContext, organisation::Organisation, provenance::Provenance,
        },
        evaluation::simulate_admitted,
    };
    use vimbai_store::{
        sqlite::SqliteGraph, BookScope, PlatformRecords, Records, StoreError, ACCESS_ATTEMPT,
    };

    let source = SqliteGraph::in_memory().unwrap();
    let scope = BookScope::new("auditor", "book");
    let now = i64::try_from(unix_seconds().unwrap()).unwrap();
    let auth = AuthenticationEvidence::from_verified_identity(
        Actor::from_identity("auditor".into()).unwrap(),
        Provenance::HostedAccessToken,
        now,
        now + 120,
    )
    .unwrap();
    let book = Book::from_tenancy(
        scope.clone(),
        "book",
        Organisation::from_tenancy(Some("org".into())).unwrap(),
    )
    .unwrap();
    let context = SecurityContext::from_admission(auth, book, None, None, now).unwrap();
    let attempt = simulate_admitted(
        &source,
        &context,
        &json!({
            "user_id": "synthetic-subject", "resource": "journal", "user_clearance": "restricted",
            "source_ip": "192.0.2.1", "timestamp": "1970-01-01T00:00:00Z", "authoritative": true,
        }),
        NonZeroUsize::new(8),
    )
    .unwrap();
    let id = attempt["id"].as_str().unwrap();
    let records = Records::new(&source, ACCESS_ATTEMPT);
    let stored = records.get(&scope, id).unwrap();
    let summary = attempt_evidence(&source, &context, id, None, None).unwrap();
    assert_eq!(summary["reason_codes"], json!(["no_policy"]));
    assert_eq!(summary["authoritative"], false);
    assert!(summary["recorded_at_unix_seconds"].as_u64().unwrap() >= now as u64);
    assert!(!summary.to_string().contains("synthetic-subject"));
    assert!(!summary.to_string().contains("192.0.2.1"));

    assert!(matches!(
        records.update(&scope, id, &json!({"granted":true})),
        Err(StoreError::Forbidden(_))
    ));
    assert!(matches!(
        records.delete(&scope, id),
        Err(StoreError::Forbidden(_))
    ));
    let platform = PlatformRecords::new(&source, ACCESS_ATTEMPT);
    platform.reinstate(&stored).unwrap();
    let mut changed = stored.clone();
    changed["source_ip"] = json!("192.0.2.2");
    assert!(matches!(
        platform.reinstate(&changed),
        Err(StoreError::Conflict(_))
    ));
    let copy = SqliteGraph::in_memory().unwrap();
    PlatformRecords::new(&copy, ACCESS_ATTEMPT)
        .reinstate(&changed)
        .unwrap();
    assert!(matches!(
        attempt_evidence(&copy, &context, id, None, None),
        Err(StoreError::Conflict(_))
    ));
}
