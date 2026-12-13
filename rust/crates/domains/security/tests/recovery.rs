#![forbid(unsafe_code)]

use std::num::NonZeroUsize;

use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine as _};
use p256::{
    ecdsa::{signature::Signer, Signature, SigningKey},
    pkcs8::EncodePublicKey,
};
use serde_json::{json, Value};
use vimbai_common::hash::sha256_hex;
use vimbai_service_security::{
    key_policy::security_domains::KeyDomain,
    verification::{
        evidence_verification::{verify_signed_checkpoint, LEDGER_CHECKPOINT_KIND},
        policy_verification::LedgerCheckpointPin,
        recovery_verification::advance_checkpoint,
        transaction_verification::LedgerPrefix,
    },
};

fn sign(signer: &SigningKey, document: &Value) -> String {
    let payload = document.to_string();
    let signature: Signature = signer.sign(payload.as_bytes());
    let signature = signature.normalize_s().unwrap_or(signature);
    json!({
        "algorithm": "ES256",
        "key_id": sha256_hex(signer.verifying_key().to_encoded_point(true).as_bytes()),
        "payload": payload, "signature": URL_SAFE_NO_PAD.encode(signature.to_bytes()),
    })
    .to_string()
}

fn checkpoint(sequence: u64, previous: Option<&str>, prefix: &LedgerPrefix) -> Value {
    json!({
        "kind": LEDGER_CHECKPOINT_KIND, "book_id": "book", "organisation_id": "org",
        "sequence": sequence, "previous_checkpoint": previous, "prefix": prefix,
        "issued_at": 10, "expires_at": 100,
    })
}

#[test]
fn independent_checkpoint_requires_scope_signature_retention_and_both_prefixes() {
    let key = SigningKey::from_slice(&[74; 32]).unwrap();
    let other = SigningKey::from_slice(&[75; 32]).unwrap();
    let spki = key.verifying_key().to_public_key_der().unwrap();
    let domain = KeyDomain::new("book".into(), Some("org".into())).unwrap();
    let budget = NonZeroUsize::new(4096).unwrap();
    let prefix = LedgerPrefix::from_verified_walk(2, sha256_hex(b"first head")).unwrap();
    let extended = LedgerPrefix::from_verified_walk(3, sha256_hex(b"later head")).unwrap();
    let rewritten = LedgerPrefix::from_verified_walk(2, sha256_hex(b"replacement head")).unwrap();
    let first = sign(&key, &checkpoint(1, None, &prefix));
    let verify =
        |signed: &str| verify_signed_checkpoint(&domain, spki.as_bytes(), signed, budget, 50);
    let first = verify(&first).unwrap();
    let retained: LedgerCheckpointPin =
        serde_json::from_value(json!({"sequence": first.sequence(), "digest": first.digest()}))
            .unwrap();
    let next_doc = checkpoint(2, Some(first.digest()), &extended);
    let signed = sign(&key, &next_doc);
    let next = verify(&signed).unwrap();
    let new_pin = advance_checkpoint(&retained, &first, &next, &prefix, &extended, 50).unwrap();
    assert!(new_pin.require_retained(&first).is_err());
    assert!(new_pin.require_retained(&next).is_ok());
    assert!(advance_checkpoint(&retained, &first, &next, &rewritten, &extended, 50).is_err());
    assert!(advance_checkpoint(&retained, &first, &next, &prefix, &extended, 100).is_err());
    let signed_by_other = sign(&other, &next_doc);
    assert!(verify(&signed_by_other).is_err());
    let other_spki = other.verifying_key().to_public_key_der().unwrap();
    let unexpected_rotation =
        verify_signed_checkpoint(&domain, other_spki.as_bytes(), &signed_by_other, budget, 50)
            .unwrap();
    assert!(advance_checkpoint(
        &retained,
        &first,
        &unexpected_rotation,
        &prefix,
        &extended,
        50
    )
    .is_err());
    let replacement = verify(&sign(
        &key,
        &checkpoint(2, Some(first.digest()), &rewritten),
    ))
    .unwrap();
    assert!(advance_checkpoint(&retained, &first, &replacement, &prefix, &rewritten, 50).is_err());

    let mut wrong = next_doc;
    wrong["organisation_id"] = json!("other");
    assert!(verify(&sign(&key, &wrong)).is_err());
    wrong["organisation_id"] = json!("org");
    wrong["kind"] = json!("vimbai.book-authority-checkpoint.v1");
    assert!(verify(&sign(&key, &wrong)).is_err());
}

#[test]
fn authenticated_recovery_rejects_a_changed_ciphertext_and_foreign_archive_identity() {
    use vimbai_service_security::{
        data_protection::backup::encryption_requirements::BookBackupKey,
        recovery::{
            backup_requirements::RecoveryLimits,
            restoration_verification::{
                seal_ledger, seal_ledger_with_time, verify_ledger, RecoveryTrust,
            },
        },
    };
    use vimbai_store::{
        dump::{Dump, Entry},
        LEDGER_ACCOUNT,
    };

    let domain = KeyDomain::new("book".into(), Some("org".into())).unwrap();
    let signer = SigningKey::from_slice(&[76; 32]).unwrap();
    let public = signer.verifying_key().to_public_key_der().unwrap();
    let now = vimbai_common::clock::unix_seconds().unwrap();
    let genesis = "0".repeat(64);
    let prefix = LedgerPrefix::from_verified_walk(0, genesis.clone()).unwrap();
    let mut document = checkpoint(1, None, &prefix);
    document["issued_at"] = json!(now);
    document["expires_at"] = json!(now + 300);
    let bytes = NonZeroUsize::new(65536).unwrap();
    let checkpoint = verify_signed_checkpoint(
        &domain,
        public.as_bytes(),
        &sign(&signer, &document),
        bytes,
        now,
    )
    .unwrap();
    let pin =
        serde_json::from_value(json!({"sequence": 1, "digest": checkpoint.digest()})).unwrap();
    let key =
        BookBackupKey::from_provider(domain, "backup-key".into(), [42u8; 32].as_slice()).unwrap();
    let limits = RecoveryLimits {
        document_bytes: bytes,
        records: NonZeroUsize::new(8).unwrap(),
        decimal_digits: NonZeroUsize::new(20).unwrap(),
    };
    let trust = RecoveryTrust {
        key: &key,
        archive_id: "one",
        checkpoint: &checkpoint,
        pin: &pin,
        limits: &limits,
        now,
    };
    let account = |book| Entry {
        kind: LEDGER_ACCOUNT.label.to_owned(),
        record: json!({"id":"acct", "book_id":book, "user_id":"actor", "account_number":"1000"}),
    };
    let source = Dump {
        records: vec![account("book"), account("foreign")],
        edges: Vec::new(),
    };
    let walk = |journal: Vec<Value>, count| {
        assert!(journal.is_empty());
        assert_eq!(count, 0);
        Ok((
            json!({"entries_checked":0, "valid":true, "errors":[], "head_hash":genesis}),
            Some(genesis.clone()),
        ))
    };

    let legacy = seal_ledger(
        &trust,
        Dump {
            records: vec![account("book")],
            edges: Vec::new(),
        },
        walk,
    )
    .unwrap();
    assert_eq!(
        verify_ledger(&trust, &legacy, walk).unwrap().sealed_at(),
        None
    );
    let archive = seal_ledger_with_time(&trust, source, walk).unwrap();
    let other = RecoveryTrust {
        archive_id: "two",
        ..trust
    };
    assert!(verify_ledger(&other, &archive, walk).is_err());
    let mut changed: Value = serde_json::from_str(&archive).unwrap();
    let mut ciphertext = changed["ciphertext"].as_str().unwrap().to_owned();
    ciphertext.replace_range(
        ..1,
        if ciphertext.starts_with('A') {
            "B"
        } else {
            "A"
        },
    );
    changed["ciphertext"] = json!(ciphertext);
    assert!(verify_ledger(&trust, &changed.to_string(), walk).is_err());
    let verified = verify_ledger(&trust, &archive, walk).unwrap();
    assert_eq!(verified.sealed_at(), Some(now));

    use vimbai_service_security::recovery::{
        activation::{approval_candidate, VerifiedActivation},
        authorisation::RequiredApproval,
        policy_requirements::PublicationPolicy,
        recovery_policy::PublicationTarget,
    };
    let destination = PublicationTarget::postgres(
        std::path::Path::new("/socket"),
        "recovery",
        "operator",
        "fresh_ledger",
    )
    .unwrap();
    let other_target = PublicationTarget::postgres(
        std::path::Path::new("/socket"),
        "recovery",
        "operator",
        "other_ledger",
    )
    .unwrap();
    let mut approval = approval_candidate(&verified, &destination).unwrap();
    approval["issued_at"] = json!(now);
    approval["expires_at"] = json!(now + 200);
    let approver = SigningKey::from_slice(&[77; 32]).unwrap();
    let approver_key = approver.verifying_key().to_public_key_der().unwrap();
    let approval_signed = sign(&approver, &approval);
    let policy = || {
        PublicationPolicy::RequireIndependentApproval(RequiredApproval {
            spki_der: approver_key.as_bytes(),
            envelope: &approval_signed,
            max_bytes: bytes,
        })
    };
    let unrelated = verify_ledger(&trust, &archive, walk).unwrap();
    assert!(VerifiedActivation::prepare(unrelated, other_target.clone(), policy()).is_err());
    let reused = verify_ledger(&trust, &archive, walk).unwrap();
    let approval_reused_key = sign(&signer, &approval);
    assert!(VerifiedActivation::prepare(
        reused,
        destination.clone(),
        PublicationPolicy::RequireIndependentApproval(RequiredApproval {
            spki_der: public.as_bytes(),
            envelope: &approval_reused_key,
            max_bytes: bytes,
        })
    )
    .is_err());
    let activation = VerifiedActivation::prepare(verified, destination.clone(), policy()).unwrap();
    activation.require_destination(&destination).unwrap();
    assert!(activation.require_destination(&other_target).is_err());
    assert!(activation.require_readback(&Dump::default()).is_err());
    activation.require_readback(activation.dump()).unwrap();
    assert_eq!(activation.dump().records.len(), 1);
    assert_eq!(activation.dump().records[0].record["book_id"], "book");
    assert_eq!(activation.dump().edges.len(), 1);
}

#[test]
fn a_logically_restored_device_registration_is_ineligible() {
    use vimbai_store::{
        dump::Dump, shared::SharedRecords, sqlite::SqliteGraph, sync_device::require_owner,
        SYNC_DEVICE,
    };

    let source = SqliteGraph::in_memory().unwrap();
    let target = SqliteGraph::in_memory().unwrap();
    let rows = SharedRecords::new(&source, SYNC_DEVICE);
    rows.create(
        "book",
        &json!({
            "id": "lost-device", "device_id": "lost-device", "member_user_id": "actor",
        }),
    )
    .unwrap();
    let before = rows.get("book", "lost-device").unwrap();
    assert!(require_owner("book", "actor", "lost-device", &before).is_ok());
    assert!(require_owner("other-book", "actor", "lost-device", &before).is_err());

    let dump = Dump::take(&source, 16).unwrap();
    dump.restore(&target).unwrap();
    let restored = SharedRecords::new(&target, SYNC_DEVICE)
        .get("book", "lost-device")
        .unwrap();
    assert_eq!(restored["restored"], true);
    assert_eq!(restored["active"], false);
    assert!(require_owner("book", "actor", "lost-device", &restored).is_err());
    assert_eq!(rows.get("book", "lost-device").unwrap(), before);
}

#[test]
fn declared_recovery_policy_checks_scope_endpoint_placement_age_and_disclosure() {
    use vimbai_service_security::{
        data_protection::export_policy::RecoveryProtection,
        recovery::{degraded_operation::RecoveryOperation, recovery_policy::PublicationTarget},
    };

    let book = KeyDomain::new("book".into(), Some("org".into())).unwrap();
    let foreign = KeyDomain::new("book".into(), Some("foreign".into())).unwrap();
    let directory = std::env::temp_dir();
    let archive = PublicationTarget::archive(&directory.join("book.sealed")).unwrap();
    let storage = PublicationTarget::sqlite(&directory.join("recovered-book")).unwrap();
    let other = PublicationTarget::sqlite(&directory.join("another-book")).unwrap();
    let spec = json!({
        "book_id": "book", "organisation_id": "org",
        "trust_model": "customer_controlled_end_to_end", "endpoint": "customer_endpoint",
        "residency": {
            "allowed_regions": ["ZW"],
            "placements": {
                (archive.digest()): {"region": "ZW", "protection": "authenticated_archive"},
                (storage.digest()): {"region": "ZW", "protection": "encrypted_storage"},
            }
        },
        "evidence": "summary",
        "retention": {"maximum_age_seconds": 20, "earliest_seal": 100},
    });
    let policy: RecoveryProtection = serde_json::from_value(spec.clone()).unwrap();

    assert!(policy
        .require_processing(&book, RecoveryOperation::Seal)
        .is_ok());
    assert!(policy
        .require_processing(&foreign, RecoveryOperation::Seal)
        .is_err());
    assert!(policy
        .require_processing(&book, RecoveryOperation::PlanSqlite)
        .is_err());
    assert!(policy
        .require_destination(RecoveryOperation::Seal, archive.digest())
        .is_ok());
    assert!(policy
        .require_destination(RecoveryOperation::RestoreSqlite, storage.digest())
        .is_ok());
    assert!(policy
        .require_destination(RecoveryOperation::RestoreSqlite, other.digest())
        .is_err());
    assert!(policy
        .require_destination(RecoveryOperation::RestoreSqlite, archive.digest())
        .is_err());
    assert!(policy.require_archive_age(Some(100), 120).is_ok());
    assert!(policy.require_archive_age(Some(100), 121).is_err());
    assert!(policy.require_archive_age(Some(99), 100).is_err());
    assert!(policy.require_archive_age(Some(121), 120).is_err());
    assert!(policy.require_archive_age(None, 120).is_err());

    let evidence = json!({"stage":"verified","verified_at":120,"archive_id":"private","prefix":{"entries":10}});
    assert_eq!(
        policy.disclose_evidence(evidence).unwrap(),
        json!({"stage":"verified","verified_at":120})
    );
    assert!(policy
        .disclose_evidence(json!({"stage":"unexpected","verified_at":120}))
        .is_err());

    let mut incompatible = spec.clone();
    incompatible["endpoint"] = json!("managed_processor");
    let incompatible: RecoveryProtection = serde_json::from_value(incompatible).unwrap();
    assert!(incompatible
        .require_processing(&book, RecoveryOperation::Verify)
        .is_err());

    let mut wrong_region = spec;
    wrong_region["residency"]["placements"][archive.digest()]["region"] = json!("ZA");
    let wrong_region: RecoveryProtection = serde_json::from_value(wrong_region).unwrap();
    assert!(wrong_region
        .require_processing(&book, RecoveryOperation::Seal)
        .is_err());
}

#[test]
fn recovery_secret_buffers_enforce_exact_length_and_diagnostics_omit_input() {
    use vimbai_service_security::{
        data_protection::memory::{
            diagnostic_redaction::recovery_code,
            zeroisation_requirements::{read_exact_key, read_sensitive},
        },
        resource_security::budgets::ByteBudget,
    };
    use vimbai_store::StoreError;

    assert!(read_exact_key(&[7u8; 32][..]).is_ok());
    assert!(read_exact_key(&[7u8; 31][..]).is_err());
    assert!(read_exact_key(&[7u8; 33][..]).is_err());
    let limit = ByteBudget::new(NonZeroUsize::new(8).unwrap());
    assert!(read_sensitive(&[7u8; 8][..], limit).is_ok());
    assert!(read_sensitive(&[7u8; 9][..], limit).is_err());
    let error = StoreError::Forbidden("private book name and local path".into());
    assert_eq!(recovery_code(&error), "security.recovery.not_authorised");
}

#[cfg(unix)]
#[test]
fn file_key_provider_rejects_group_read_access() {
    use std::{
        fs::{File, OpenOptions},
        io::Write,
        os::unix::fs::{OpenOptionsExt, PermissionsExt},
    };
    use vimbai_service_security::key_policy::backup_keys::import_book_backup_key;

    let path = std::env::temp_dir().join(vimbai_common::ids::service_id());
    let mut file = OpenOptions::new()
        .mode(0o600)
        .write(true)
        .create_new(true)
        .open(&path)
        .unwrap();
    file.write_all(&[11; 32]).unwrap();
    let domain = KeyDomain::new("book".into(), None).unwrap();
    let opened =
        || import_book_backup_key(domain.clone(), "backup".into(), File::open(&path).unwrap());
    assert!(opened().is_ok());
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o640)).unwrap();
    assert!(opened().is_err());
    std::fs::remove_file(path).unwrap();
}

#[test]
fn backup_key_custody_checks_distinct_current_signers_and_the_exact_operation() {
    use std::num::NonZeroU64;
    use vimbai_service_security::{
        key_policy::recovery::{
            authorisation::{GrantScope, KeyUse, CUSTODY_GRANT_KIND},
            custodian_policy::Custodian,
            threshold_policy::CustodyPolicy,
        },
        recovery::recovery_policy::PublicationTarget,
    };

    let domain = KeyDomain::new("book".into(), Some("org".into())).unwrap();
    let checkpoint_signer = SigningKey::from_slice(&[83; 32]).unwrap();
    let left = SigningKey::from_slice(&[84; 32]).unwrap();
    let right = SigningKey::from_slice(&[85; 32]).unwrap();
    let now = 150u64;
    let bytes = NonZeroUsize::new(8192).unwrap();
    let publication_target =
        PublicationTarget::sqlite(&std::env::temp_dir().join("recover-book")).unwrap();
    let cp_key = checkpoint_signer
        .verifying_key()
        .to_public_key_der()
        .unwrap();
    let prefix = LedgerPrefix::from_verified_walk(0, "0".repeat(64)).unwrap();
    let mut document = checkpoint(1, None, &prefix);
    document["issued_at"] = json!(100);
    document["expires_at"] = json!(250);
    let cp = verify_signed_checkpoint(
        &domain,
        cp_key.as_bytes(),
        &sign(&checkpoint_signer, &document),
        bytes,
        now,
    )
    .unwrap();
    let member = |id: &str, key: &SigningKey, revoked| {
        Custodian::from_provider(
            id.into(),
            key.verifying_key().to_public_key_der().unwrap().as_bytes(),
            100,
            230,
            revoked,
        )
        .unwrap()
    };
    let policy = CustodyPolicy::from_configuration(
        domain.clone(),
        NonZeroUsize::new(2).unwrap(),
        NonZeroU64::new(90).unwrap(),
        bytes,
        [member("a", &left, None), member("b", &right, Some(180))],
    )
    .unwrap();
    let scope = GrantScope {
        archive: "archive",
        key_id: "backup",
        recipient: "operator",
        operation: KeyUse::RestoreSqlite,
        destination: Some(publication_target.digest()),
        checkpoint: &cp,
    };
    let grant = |id, key: &SigningKey, archive: &str| {
        sign(
            key,
            &json!({
                "kind": CUSTODY_GRANT_KIND, "book_id": "book", "organisation_id": "org",
                "archive_id": archive, "backup_key_id": "backup", "recipient": "operator", "operation": "restore_sqlite",
                "destination_sha256": publication_target.digest(), "retained_checkpoint": cp.digest(),
                "custody_policy_sha256": policy.digest(), "custodian_id": id, "issued_at": 140, "expires_at": 200,
            }),
        )
    };
    let a = grant("a", &left, "archive");
    let b = grant("b", &right, "archive");
    assert!(policy
        .authorise(&scope, std::slice::from_ref(&a), now)
        .is_err());
    assert!(policy
        .authorise(&scope, &[a.clone(), a.clone()], now)
        .is_err());
    assert!(policy
        .authorise(&scope, &[a.clone(), grant("b", &right, "foreign")], now)
        .is_err());
    let wrong_operation = GrantScope {
        operation: KeyUse::PlanSqlite,
        ..scope
    };
    assert!(policy
        .authorise(&wrong_operation, &[a.clone(), b.clone()], now)
        .is_err());
    let valid = policy
        .authorise(&scope, &[a.clone(), b.clone()], now)
        .unwrap();
    assert!(valid.require_current(&domain, "backup", 179).is_ok());
    assert!(valid.require_current(&domain, "backup", 180).is_err());
    assert!(valid.require_current(&domain, "wrong-key", 179).is_err());
    assert!(valid
        .require_current(
            &KeyDomain::new("book".into(), Some("other-org".into())).unwrap(),
            "backup",
            179
        )
        .is_err());
    assert!(policy.authorise(&scope, &[a, b], 180).is_err());
}
