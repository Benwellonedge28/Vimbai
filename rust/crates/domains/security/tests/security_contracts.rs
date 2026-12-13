#![forbid(unsafe_code)]

use std::{collections::BTreeSet, num::NonZeroUsize};

use p256::pkcs8::EncodePublicKey;
use serde_json::json;
use vimbai_common::hash::sha256_hex;
use vimbai_service_security::{
    cryptographic_policy::domain_separation::DocumentPurpose,
    delegation::{
        chains::{verify_chain, ChainBudget},
        grants::SignedGrant,
        revocation::DelegationRevocations,
        verification::{verify_operation, OperationChallenge},
    },
};

mod support;
use support::{
    contexts::authenticated_actor,
    evidence::{public_key_id, sign_document},
    fixtures::DelegationFixture,
    policies::root_authority,
};

fn size(value: usize) -> NonZeroUsize {
    NonZeroUsize::new(value).unwrap()
}

#[test]
fn delegation_chain_requires_attenuation_current_authority_and_leaf_proof() {
    let fixture = DelegationFixture::new();
    let (root, revision, epoch) = root_authority(&fixture);
    let active = DelegationRevocations::from_authority(
        fixture.domain.clone(),
        epoch.clone(),
        BTreeSet::new(),
        BTreeSet::new(),
    )
    .unwrap();
    let root_der = fixture.root.verifying_key().to_public_key_der().unwrap();
    let branch_der = fixture.branch.verifying_key().to_public_key_der().unwrap();
    let leaf_der = fixture.leaf.verifying_key().to_public_key_der().unwrap();
    let grant_document = json!({
        "kind": DocumentPurpose::DelegationGrant.kind(), "issuer": "owner", "delegate": "supervisor",
        "delegate_key": public_key_id(&fixture.branch), "parent": null,
        "book_id": "book-a", "organisation_id": "organisation-a", "device_id": "tablet",
        "operations": ["journal:post"], "starts_at": 95, "expires_at": 160,
        "maximum_operations": 8, "remaining_hops": 1,
        "policy_revision": revision, "revocation_epoch": epoch,
    });
    let (first, parent) = sign_document(&fixture.root, &grant_document);
    let mut child = grant_document;
    child["issuer"] = json!("supervisor");
    child["delegate"] = json!("operator");
    child["delegate_key"] = json!(public_key_id(&fixture.leaf));
    child["parent"] = json!(parent);
    child["starts_at"] = json!(106);
    child["expires_at"] = json!(140);
    child["maximum_operations"] = json!(3);
    child["remaining_hops"] = json!(0);
    let (second, leaf) = sign_document(&fixture.branch, &child);
    let signed_links = [
        SignedGrant {
            envelope: &first,
            issuer_spki: root_der.as_bytes(),
        },
        SignedGrant {
            envelope: &second,
            issuer_spki: branch_der.as_bytes(),
        },
    ];
    let budget = ChainBudget {
        maximum_links: size(4),
        maximum_envelope_bytes: size(4000),
        maximum_total_bytes: size(8000),
    };
    let verified = verify_chain(&root, &signed_links, &active, &budget, fixture.time).unwrap();
    assert_eq!(verified.delegate(), "operator");
    assert_eq!(verified.leaf_digest(), leaf);

    let context = authenticated_actor(&fixture.domain, "operator");
    let challenge = OperationChallenge {
        device_id: Some("tablet"),
        operation: "journal:post",
        nonce: "challenge-a",
        expires_at: 125,
        command: b"checked journal operation",
    };
    let proof_document = json!({
        "kind": DocumentPurpose::DelegationOperationProof.kind(), "grant_digest": leaf,
        "nonce": challenge.nonce, "command_sha256": sha256_hex(challenge.command),
        "operation": challenge.operation, "device_id": challenge.device_id, "ordinal": 3,
    });
    let proof = sign_document(&fixture.leaf, &proof_document).0;
    let result = verify_operation(
        &verified,
        &context,
        &challenge,
        &proof,
        leaf_der.as_bytes(),
        size(4000),
        fixture.time,
        &revision,
        &active,
    )
    .unwrap();
    assert_eq!(result.grants(), &[parent.clone(), leaf]);
    let quotas: Vec<_> = result
        .quotas()
        .iter()
        .map(|quota| quota.maximum_operations)
        .collect();
    assert_eq!(quotas, vec![12, 8, 3]);
    assert_eq!(result.nonce(), "challenge-a");
    assert_eq!(result.ordinal(), 3);
    assert_eq!(result.deadline(), 125);

    let wrong_command = OperationChallenge {
        command: b"different operation",
        ..challenge
    };
    assert!(verify_operation(
        &verified,
        &context,
        &wrong_command,
        &proof,
        leaf_der.as_bytes(),
        size(4000),
        fixture.time,
        &revision,
        &active,
    )
    .is_err());
    let forged_proof = sign_document(&fixture.branch, &proof_document).0;
    assert!(verify_operation(
        &verified,
        &context,
        &challenge,
        &forged_proof,
        leaf_der.as_bytes(),
        size(4000),
        fixture.time,
        &revision,
        &active,
    )
    .is_err());
    let revoked = DelegationRevocations::from_authority(
        fixture.domain.clone(),
        epoch.clone(),
        BTreeSet::from([parent]),
        BTreeSet::new(),
    )
    .unwrap();
    assert!(verify_operation(
        &verified,
        &context,
        &challenge,
        &proof,
        leaf_der.as_bytes(),
        size(4000),
        fixture.time,
        &revision,
        &revoked,
    )
    .is_err());
    assert!(verify_operation(
        &verified,
        &context,
        &challenge,
        &proof,
        leaf_der.as_bytes(),
        size(4000),
        fixture.time,
        &sha256_hex(b"new policy"),
        &active,
    )
    .is_err());

    for (field, replacement) in [
        ("operations", json!(["journal:reverse"])),
        ("device_id", json!(null)),
        ("book_id", json!("book-b")),
        ("maximum_operations", json!(9)),
        ("remaining_hops", json!(1)),
        ("expires_at", json!(161)),
        ("delegate", json!("owner")),
        ("parent", json!(sha256_hex(b"unrelated parent"))),
    ] {
        let mut widened = child.clone();
        widened[field] = replacement;
        let signed = sign_document(&fixture.branch, &widened).0;
        assert!(
            verify_chain(
                &root,
                &[
                    SignedGrant {
                        envelope: &first,
                        issuer_spki: root_der.as_bytes()
                    },
                    SignedGrant {
                        envelope: &signed,
                        issuer_spki: branch_der.as_bytes()
                    },
                ],
                &active,
                &budget,
                fixture.time
            )
            .is_err(),
            "{field} must fail"
        );
    }
    let short_budget = ChainBudget {
        maximum_total_bytes: size(100),
        ..budget
    };
    assert!(verify_chain(&root, &signed_links, &active, &short_budget, fixture.time).is_err());
}
