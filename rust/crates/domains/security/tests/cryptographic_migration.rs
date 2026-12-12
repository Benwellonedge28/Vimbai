#![forbid(unsafe_code)]

use std::{cell::Cell, num::NonZeroUsize};

use p256::{ecdsa::SigningKey, pkcs8::EncodePublicKey};
use serde_json::{json, Value};
use vimbai_service_security::{
    cryptographic_policy::{
        domain_separation::DocumentPurpose,
        migration::{MigrationPolicy, RetainedEvidence},
        post_quantum::{
            compatibility::{ProviderSuites, Suite},
            hybrid_policy::{verify_required, SignatureParts, SignatureVerifier},
            ClassicalGroup, KeyEstablishment, MlKem, PostQuantumSignature, SignatureSuite,
        },
    },
    key_policy::security_domains::KeyDomain,
};
use vimbai_store::StoreError;

#[path = "support/signed_envelope.rs"]
mod signed_envelope;

fn suites() -> (Suite, Suite) {
    (
        Suite {
            establishment: KeyEstablishment::Classical {
                group: ClassicalGroup::P256,
            },
            signature: SignatureSuite::Es256,
        },
        Suite {
            establishment: KeyEstablishment::Hybrid {
                group: ClassicalGroup::X25519,
                kem: MlKem::MlKem768,
            },
            signature: SignatureSuite::HybridEs256 {
                algorithm: PostQuantumSignature::MlDsa65,
            },
        },
    )
}

#[test]
fn live_cutover_requires_the_exact_supported_successor() {
    let (legacy, hybrid) = suites();
    let policy = MigrationPolicy::new(legacy, hybrid, 100, 200).unwrap();
    let both = [legacy, hybrid];
    let provider = ProviderSuites::from_trusted_configuration(&both);
    assert!(policy.require_live_suite(&provider, legacy, 99).is_ok());
    assert!(policy.require_live_suite(&provider, legacy, 100).is_err());
    assert!(policy.require_live_suite(&provider, hybrid, 100).is_ok());
    let mixed = Suite {
        establishment: legacy.establishment,
        ..hybrid
    };
    assert!(policy.require_live_suite(&provider, mixed, 100).is_err());
    let previous = [legacy];
    let provider = ProviderSuites::from_trusted_configuration(&previous);
    assert!(policy.require_live_suite(&provider, hybrid, 100).is_err());
}

#[test]
fn classical_archive_verification_requires_scope_exact_pin_and_retention_window() {
    let (legacy, hybrid) = suites();
    let policy = MigrationPolicy::new(legacy, hybrid, 100, 200).unwrap();
    let key = SigningKey::from_slice(&[63; 32]).unwrap();
    let verifying = key.verifying_key().to_public_key_der().unwrap();
    let purpose = DocumentPurpose::IncidentAttestation;
    let payload = json!({ "kind": purpose.kind(), "book_id": "book", "organisation_id": "org" });
    let revision = vimbai_common::hash::sha256_hex(payload.to_string().as_bytes());
    let envelope: Value = serde_json::from_str(&signed_envelope::envelope(&key, payload)).unwrap();
    let domain = KeyDomain::new("book".into(), Some("org".into())).unwrap();
    let foreign = KeyDomain::new("book".into(), Some("foreign".into())).unwrap();
    let verify = |domain: &KeyDomain, pin: &str, pinned_at, now| {
        policy.verify_retained_es256(
            RetainedEvidence {
                domain,
                purpose,
                revision: pin,
                pinned_at,
                maximum_payload_bytes: NonZeroUsize::new(1000).unwrap(),
            },
            verifying.as_bytes(),
            &envelope,
            now,
        )
    };
    assert!(verify(&domain, &revision, 99, 100).is_ok());
    assert!(verify(&domain, &revision, 99, 200).is_err());
    assert!(verify(&domain, &revision, 100, 120).is_err());
    assert!(verify(&foreign, &revision, 99, 120).is_err());
    assert!(verify(&domain, &"0".repeat(64), 99, 120).is_err());
}

struct TestVerifier {
    classical_checks: Cell<usize>,
    pq_checks: Cell<usize>,
}

impl SignatureVerifier for TestVerifier {
    fn verify_es256(&self, payload: &[u8], signature: &[u8]) -> Result<(), StoreError> {
        self.classical_checks.set(self.classical_checks.get() + 1);
        assert_eq!(payload, b"exact payload");
        assert_eq!(signature, b"classical part");
        Ok(())
    }

    fn verify_post_quantum(
        &self,
        algorithm: PostQuantumSignature,
        payload: &[u8],
        signature: &[u8],
    ) -> Result<(), StoreError> {
        self.pq_checks.set(self.pq_checks.get() + 1);
        assert_eq!(algorithm, PostQuantumSignature::MlDsa65);
        assert_eq!(payload, b"exact payload");
        if signature != b"valid pq part" {
            return Err(StoreError::Invalid("failed post-quantum check".into()));
        }
        Ok(())
    }
}

#[test]
fn hybrid_requires_both_checks_over_the_same_payload() {
    let (_, hybrid) = suites();
    let provider = TestVerifier {
        classical_checks: Cell::new(0),
        pq_checks: Cell::new(0),
    };
    let verify = |post_quantum| {
        verify_required(
            hybrid.signature,
            &provider,
            b"exact payload",
            SignatureParts {
                es256: Some(b"classical part"),
                post_quantum,
            },
        )
    };
    assert!(verify(None).is_err());
    assert_eq!(
        (provider.classical_checks.get(), provider.pq_checks.get()),
        (0, 0)
    );
    assert!(verify(Some(b"invalid")).is_err());
    assert!(verify(Some(b"valid pq part")).is_ok());
    assert_eq!(
        (provider.classical_checks.get(), provider.pq_checks.get()),
        (2, 2)
    );
}
