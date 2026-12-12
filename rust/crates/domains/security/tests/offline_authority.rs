#![forbid(unsafe_code)]

use std::{
    collections::BTreeSet,
    num::{NonZeroU64, NonZeroUsize},
};

use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine as _};
use p256::{
    ecdsa::{signature::Signer, Signature, SigningKey},
    pkcs8::EncodePublicKey,
};
use serde_json::{json, Value};
use vimbai_common::hash::sha256_hex;
use vimbai_service_security::{
    context::{
        actor::Actor, authentication_evidence::AuthenticationEvidence, book::Book,
        builder::SecurityContext, organisation::Organisation, provenance::Provenance,
    },
    cryptographic_policy::domain_separation::DocumentPurpose,
    key_policy::security_domains::KeyDomain,
    offline_security::{
        authority_model::{OfflineAuthority, OfflineEffect},
        delegated_authority::{admit_replica_command, ReplicaTrust},
        local_security_context::LocalSecurityContext,
        permissions::{
            restrictions::LeaseRestrictions, scope::JournalOperation, verification::verify_lease,
        },
        reconciliation::{
            conflict_evidence::sequence_conflict,
            quarantine_requirements::{submission_quarantine, QuarantineReason},
        },
        time::{clock_rollback::ClockAnchor, trusted_time_contract::TrustedTimeWindow},
        transactions::{
            provisional_evidence::verify_provisional, sequence_requirements::SequenceOutcome,
        },
    },
};
use vimbai_store::BookScope;

fn context(book_id: &str, provenance: Provenance) -> SecurityContext {
    let identity = AuthenticationEvidence::from_verified_identity(
        Actor::from_identity("clerk".into()).unwrap(),
        provenance,
        100,
        200,
    )
    .unwrap();
    let book = Book::from_tenancy(
        BookScope::new("clerk", book_id),
        book_id,
        Organisation::from_tenancy(Some("organisation".into())).unwrap(),
    )
    .unwrap();
    SecurityContext::from_admission(identity, book, None, None, 105).unwrap()
}

fn key_id(key: &SigningKey) -> String {
    sha256_hex(key.verifying_key().to_encoded_point(true).as_bytes())
}

fn sign(key: &SigningKey, document: &Value) -> (String, String) {
    let payload = document.to_string();
    let digest = sha256_hex(payload.as_bytes());
    let signature: Signature = key.sign(payload.as_bytes());
    let signature = signature.normalize_s().unwrap_or(signature);
    (
        json!({
            "algorithm": "ES256", "key_id": key_id(key), "payload": payload,
            "signature": URL_SAFE_NO_PAD.encode(signature.to_bytes()),
        })
        .to_string(),
        digest,
    )
}

#[test]
fn authorised_replica_commands_are_provisional_and_sequence_is_exact() {
    let issuer = SigningKey::from_slice(&[17; 32]).unwrap();
    let device = SigningKey::from_slice(&[18; 32]).unwrap();
    let issuer_der = issuer.verifying_key().to_public_key_der().unwrap();
    let device_der = device.verifying_key().to_public_key_der().unwrap();
    let context = context("shared-book", Provenance::LocalAuthentication);
    let domain = KeyDomain::new("shared-book".into(), Some("organisation".into())).unwrap();
    let time = TrustedTimeWindow::from_provider(104, 106, 2, ClockAnchor::from_retained_bound(104))
        .unwrap();
    let local =
        LocalSecurityContext::admit(&context, &domain, OfflineAuthority::SharedReplica, time)
            .unwrap();
    let limits = LeaseRestrictions {
        maximum_duration: NonZeroU64::new(30).unwrap(),
        maximum_commands: NonZeroU64::new(2).unwrap(),
        lease_bytes: NonZeroUsize::new(4000).unwrap(),
        submission_bytes: NonZeroUsize::new(4000).unwrap(),
        command_bytes: NonZeroUsize::new(400).unwrap(),
        allowed_operations: BTreeSet::from([JournalOperation::Post]),
    };
    let epoch = sha256_hex(b"revocation state");
    let trust = ReplicaTrust {
        domain: &domain,
        device_id: "phone",
        issuer_public_key: issuer_der.as_bytes(),
        device_public_key: device_der.as_bytes(),
        restrictions: &limits,
        expected_revocation_epoch: &epoch,
        key_expiry: Some(119),
    };
    let lease_document = json!({
        "kind": DocumentPurpose::OfflineLease.kind(),
        "scope": {
            "book_id": "shared-book", "organisation_id": "organisation",
            "actor_id": "clerk", "device_id": "phone", "operations": ["journal:post"],
        },
        "device_key_id": key_id(&device), "policy_revision": sha256_hex(b"policy"),
        "revocation_epoch": epoch,
        "starts_at": 103, "expires_at": 120, "maximum_sequence": 2,
    });
    let (signed_lease, lease_digest) = sign(&issuer, &lease_document);
    let command = |sequence, previous, bytes: &str| {
        json!({
            "kind": DocumentPurpose::OfflineJournalSubmission.kind(),
            "lease_digest": lease_digest, "device_id": "phone", "sequence": sequence,
            "previous_submission": previous, "operation": "journal:post", "command": bytes, "recorded_at": 105,
        })
    };
    let (signed_first, first_digest) =
        sign(&device, &command(1, None, "{\"description\":\"first\"}"));
    let (lease, first, state) =
        admit_replica_command(&local, &trust, &signed_lease, &signed_first, time, None).unwrap();
    assert_eq!(state, SequenceOutcome::Advance);
    assert_eq!(first.anchor().submission_digest(), first_digest);
    assert_eq!(
        first.command_digest(),
        sha256_hex(br#"{"description":"first"}"#)
    );
    assert_eq!(
        OfflineAuthority::SharedReplica.local_effect(),
        OfflineEffect::PendingReconciliation
    );
    assert_eq!(
        OfflineAuthority::StandaloneBook.local_effect(),
        OfflineEffect::LocalAuthoritative
    );
    assert_eq!(
        verify_provisional(
            &signed_first,
            device_der.as_bytes(),
            &lease,
            &limits,
            time,
            Some(first.anchor()),
        )
        .unwrap()
        .1,
        SequenceOutcome::Replay
    );

    let (fork, _) = sign(&device, &command(1, None, "{\"description\":\"fork\"}"));
    assert!(verify_provisional(
        &fork,
        device_der.as_bytes(),
        &lease,
        &limits,
        time,
        Some(first.anchor())
    )
    .is_err());
    let (isolated, _) =
        verify_provisional(&fork, device_der.as_bytes(), &lease, &limits, time, None).unwrap();
    let conflict = sequence_conflict(first.anchor(), isolated.anchor()).unwrap();
    assert_eq!(conflict["code"], "offline.sequence_conflict");
    assert!(conflict.get("command").is_none());
    let quarantine =
        submission_quarantine(&lease, &isolated, QuarantineReason::SequenceConflict).unwrap();
    assert_eq!(quarantine["scope"], "offline_submission");

    let (signed_second, _) = sign(&device, &command(2, Some(first_digest.as_str()), "{}"));
    assert!(verify_provisional(
        &signed_second,
        device_der.as_bytes(),
        &lease,
        &limits,
        time,
        None
    )
    .is_err());
    assert!(verify_provisional(
        &signed_second,
        device_der.as_bytes(),
        &lease,
        &limits,
        time,
        Some(first.anchor())
    )
    .is_ok());
    assert!(verify_provisional(
        &signed_first,
        issuer_der.as_bytes(),
        &lease,
        &limits,
        time,
        None
    )
    .is_err());

    let mut widened = lease_document;
    widened["scope"]["operations"] = json!(["journal:post", "journal:reverse"]);
    assert!(verify_lease(
        &sign(&issuer, &widened).0,
        issuer_der.as_bytes(),
        &domain,
        &local,
        "phone",
        &limits,
        time,
    )
    .is_err());
    assert!(verify_lease(
        &signed_lease,
        issuer_der.as_bytes(),
        &domain,
        &local,
        "other-phone",
        &limits,
        time
    )
    .is_err());
    let expired = TrustedTimeWindow::from_provider(119, 120, 2, time.next_anchor()).unwrap();
    assert!(verify_provisional(
        &signed_first,
        device_der.as_bytes(),
        &lease,
        &limits,
        expired,
        None
    )
    .is_err());
    assert!(TrustedTimeWindow::from_provider(103, 105, 2, time.next_anchor()).is_err());
}

#[test]
fn hosted_authentication_cannot_be_reused_as_local_admission() {
    let hosted = context("local-book", Provenance::HostedAccessToken);
    let domain = KeyDomain::new("local-book".into(), Some("organisation".into())).unwrap();
    let time = TrustedTimeWindow::from_provider(105, 105, 0, ClockAnchor::from_retained_bound(105))
        .unwrap();
    assert!(
        LocalSecurityContext::admit(&hosted, &domain, OfflineAuthority::StandaloneBook, time)
            .is_err()
    );
}

#[test]
fn provisional_record_encryption_binds_scope_and_detects_changes() {
    use p256::elliptic_curve::zeroize::Zeroizing;
    use vimbai_service_security::data_protection::storage::{
        context_binding::StorageBinding, encryption_requirements::BookStorageKey,
    };

    let domain = KeyDomain::new("shared-book".into(), Some("organisation".into())).unwrap();
    let key = BookStorageKey::from_provider(
        domain.clone(),
        "offline-key-1".into(),
        Zeroizing::new([39; 32]),
    )
    .unwrap();
    let binding = StorageBinding {
        domain: &domain,
        actor: "clerk",
        device: "phone",
        stream_digest: "lease",
        sequence: 2,
        submission_digest: "command",
    };
    let secret = b"confidential provisional journal detail";
    let sealed = key.seal_offline_record(&binding, secret).unwrap();
    assert!(!sealed.contains(std::str::from_utf8(secret).unwrap()));
    assert_ne!(sealed, key.seal_offline_record(&binding, secret).unwrap());
    assert_eq!(
        key.open_offline_record(&binding, &sealed)
            .unwrap()
            .as_slice(),
        secret
    );
    let wrong_sequence = StorageBinding {
        sequence: 3,
        ..binding
    };
    assert!(key.open_offline_record(&wrong_sequence, &sealed).is_err());

    let original = StorageBinding {
        sequence: 2,
        ..wrong_sequence
    };
    let mut altered: Value = serde_json::from_str(&sealed).unwrap();
    let salt_byte = altered["salt"][0].as_u64().unwrap();
    altered["salt"][0] = json!(salt_byte ^ 1);
    assert!(key
        .open_offline_record(&original, &altered.to_string())
        .is_err());
    altered["suite"] = json!("plaintext");
    assert!(key
        .open_offline_record(&original, &altered.to_string())
        .is_err());
}
