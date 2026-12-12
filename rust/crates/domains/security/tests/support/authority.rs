//! Signed Book authority fixtures shared by lifecycle and concurrency checks.

use std::num::NonZeroUsize;

use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine as _};
use p256::ecdsa::{signature::Signer, Signature, SigningKey};
use serde_json::{json, Value};
use vimbai_rbac::{Assignment, Role};
use vimbai_service_security::{
    context::{
        actor::Actor, authentication_evidence::AuthenticationEvidence, book::Book,
        builder::SecurityContext, organisation::Organisation, provenance::Provenance,
    },
    policies::registry::{SnapshotBudget, AUTHORITY_DOCUMENT_KIND},
};
use vimbai_store::BookScope;

pub(super) fn context(actor: &str, book: &str, now: u64) -> SecurityContext {
    context_for_org(actor, book, Some("org"), now)
}

pub(super) fn context_for_org(actor: &str, book: &str, org: Option<&str>, now: u64) -> SecurityContext {
    let authentication = AuthenticationEvidence::from_verified_identity(
        Actor::from_identity(actor.into()).unwrap(), Provenance::HostedAccessToken,
        now as i64, now as i64 + 300,
    ).unwrap();
    let book = Book::from_tenancy(
        BookScope::new(actor, book), book,
        Organisation::from_tenancy(org.map(str::to_owned)).unwrap(),
    ).unwrap();
    SecurityContext::from_admission(authentication, book, None, None, now as i64).unwrap()
}

pub(super) fn snapshot(
    key: &SigningKey,
    now: u64,
    previous: Option<&str>,
    deny_journals: bool,
    require_mfa: bool,
) -> String {
    snapshot_for_scope(key, now, previous, deny_journals, require_mfa, Some("org"))
}

pub(super) fn snapshot_for_scope(
    key: &SigningKey,
    now: u64,
    previous: Option<&str>,
    deny_journals: bool,
    require_mfa: bool,
    org: Option<&str>,
) -> String {
    let namespace = org.unwrap_or("vimbai.book:book");
    let payload = json!({
        "kind": AUTHORITY_DOCUMENT_KIND,
        "book_id": "book",
        "organisation_id": org,
        "publisher_id": "actor",
        "previous_revision": previous,
        "effective_at": now,
        "expires_at": now + 300,
        "roles": [Role::new("poster", namespace, "poster", &["journal:post"])],
        "role_assignments": [Assignment {
            id: "assignment".into(), user_id: "actor".into(), organization_id: namespace.into(),
            role_id: "poster".into(), assigned_at_micros: (now as i64) * 1_000_000,
            assigned_by: "issuer".into(), expires_at_micros: 0,
        }],
        "attribute_default": "allow",
        "attribute_rules": [],
        "book_rules": [{
            "resource_type": "journal", "action": "post",
            "deny": deny_journals, "any_of_roles": [], "verified_addresses": [],
            "require_mfa": require_mfa, "require_device": false,
        }],
    });
    envelope(key, payload)
}

pub(super) fn envelope(key: &SigningKey, payload: Value) -> String {
    let payload = payload.to_string();
    let signature: Signature = key.sign(payload.as_bytes());
    let signature = signature.normalize_s().unwrap_or(signature);
    let key_id = vimbai_common::hash::sha256_hex(key.verifying_key().to_encoded_point(true).as_bytes());
    json!({
        "algorithm": "ES256", "key_id": key_id, "payload": payload,
        "signature": URL_SAFE_NO_PAD.encode(signature.to_bytes()),
    }).to_string()
}

pub(super) fn budget() -> SnapshotBudget {
    SnapshotBudget {
        envelope_bytes: NonZeroUsize::new(20_000).unwrap(),
        records: NonZeroUsize::new(40).unwrap(),
    }
}
