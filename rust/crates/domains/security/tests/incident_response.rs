#![forbid(unsafe_code)]

use std::num::{NonZeroU64, NonZeroUsize};

use p256::{ecdsa::SigningKey, pkcs8::EncodePublicKey};
use serde_json::json;
use vimbai_service_security::{
    incident_response::{
        escalation::{self, Escalation},
        incident::Event,
        AttestationTrust, Category, Checkpoint, EvidencePolicy, Incident, NoticePolicy, Phase,
        ATTESTATION_KIND,
    },
    key_policy::security_domains::KeyDomain,
};

#[path = "support/signed_envelope.rs"]
mod signed_envelope;

fn policy(book: &str, responder: &SigningKey, reviewer: &SigningKey) -> EvidencePolicy {
    let responder = responder.verifying_key().to_public_key_der().unwrap();
    let reviewer = reviewer.verifying_key().to_public_key_der().unwrap();
    EvidencePolicy::new(
        KeyDomain::new(book.into(), Some("org".into())).unwrap(),
        AttestationTrust {
            responder_spki: responder.as_bytes(),
            reviewer_spki: reviewer.as_bytes(),
            maximum_document_bytes: NonZeroUsize::new(4000).unwrap(),
            maximum_attestation_seconds: NonZeroU64::new(60).unwrap(),
        },
        NoticePolicy::CriticalRequireDispatch,
    )
    .unwrap()
}

fn evidence(
    key: &SigningKey,
    incident: &Incident,
    book: &str,
    checkpoint: Checkpoint,
    now: u64,
) -> String {
    let artifact = serde_json::to_vec(&checkpoint).unwrap();
    signed_envelope::envelope(
        key,
        json!({
            "kind": ATTESTATION_KIND,
            "book_id": book,
            "organisation_id": "org",
            "incident_digest": incident.digest(),
            "previous": incident.head(),
            "phase": incident.phase(),
            "checkpoint": checkpoint,
            "artifact_sha256": vimbai_common::hash::sha256_hex(&artifact),
            "issued_at": now,
            "expires_at": now + 60,
        }),
    )
}

#[test]
fn device_incident_replays_receipts_and_requires_separate_recovery_reviewer() {
    use Checkpoint::*;

    let responder = SigningKey::from_slice(&[61; 32]).unwrap();
    let reviewer = SigningKey::from_slice(&[62; 32]).unwrap();
    let policy = policy("book", &responder, &reviewer);
    let now = vimbai_common::clock::unix_seconds().unwrap();
    let open = || {
        Incident::open(
            "incident-1".into(),
            &policy,
            Category::DeviceCompromise,
            Some("device-1"),
            true,
            now,
        )
        .unwrap()
    };
    let mut incident = open();
    let mut log = Vec::new();

    assert_eq!(escalation::required(&incident), Escalation::IncidentCommand);
    let early = evidence(&responder, &incident, "book", DeviceQuarantined, now);
    assert!(incident
        .accept_live(&policy, DeviceQuarantined, &early)
        .is_err());
    let foreign = evidence(&responder, &incident, "foreign", PreservedOriginal, now);
    assert!(incident
        .accept_live(&policy, PreservedOriginal, &foreign)
        .is_err());
    assert_eq!(incident.head(), incident.digest());

    for (checkpoint, key) in [
        (PreservedOriginal, &responder),
        (ConfirmedScope, &responder),
        (DeviceQuarantined, &responder),
        (OfflineGrantsRevoked, &responder),
        (PendingSubmissionsReviewed, &responder),
        (SynchronizationReconciled, &reviewer),
        (ProtectedHistoryVerified, &reviewer),
    ] {
        if checkpoint == SynchronizationReconciled {
            let wrong = evidence(&responder, &incident, "book", checkpoint, now);
            assert!(incident.accept_live(&policy, checkpoint, &wrong).is_err());
        }
        let envelope = evidence(key, &incident, "book", checkpoint, now);
        let accepted_at = incident
            .accept_live(&policy, checkpoint, &envelope)
            .unwrap();
        log.push((accepted_at, checkpoint, envelope));
    }
    assert_eq!(incident.phase(), Phase::Recovered);
    assert_eq!(
        escalation::required(&incident),
        Escalation::IndependentReview
    );
    let no_notice = evidence(&reviewer, &incident, "book", ClosureReviewed, now);
    assert!(incident
        .accept_live(&policy, ClosureReviewed, &no_notice)
        .is_err());
    let insufficient = evidence(&responder, &incident, "book", NoticeDecisionRecorded, now);
    assert!(incident
        .accept_live(&policy, NoticeDecisionRecorded, &insufficient)
        .is_err());

    for (checkpoint, key) in [(NoticeDispatched, &responder), (ClosureReviewed, &reviewer)] {
        let envelope = evidence(key, &incident, "book", checkpoint, now);
        let accepted_at = incident
            .accept_live(&policy, checkpoint, &envelope)
            .unwrap();
        log.push((accepted_at, checkpoint, envelope));
    }
    assert_eq!(incident.phase(), Phase::Closed);
    let events = || {
        log.iter().map(|(accepted_at, checkpoint, envelope)| Event {
            accepted_at: *accepted_at,
            checkpoint: *checkpoint,
            signed_envelope: envelope,
        })
    };
    assert!(open()
        .replay(&policy, events().take(log.len() - 1), incident.head())
        .is_err());
    let recovered = open().replay(&policy, events(), incident.head()).unwrap();
    assert_eq!(recovered.phase(), Phase::Closed);
}
