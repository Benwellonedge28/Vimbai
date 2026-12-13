#![forbid(unsafe_code)]

use serde_json::json;
use vimbai_service_security::{
    access_evidence::queries::{attempt_evidence, list_attempts},
    context::{
        actor::Actor, authentication_evidence::AuthenticationEvidence, book::Book,
        builder::SecurityContext, organisation::Organisation, provenance::Provenance,
    },
};
use vimbai_store::{sqlite::SqliteGraph, BookScope, Records, StoreError, ACCESS_ATTEMPT};

#[test]
fn an_unsealed_legacy_attempt_remains_visible_only_as_compatibility_history() {
    let graph = SqliteGraph::in_memory().unwrap();
    let scope = BookScope::new("owner", "book");
    Records::new(&graph, ACCESS_ATTEMPT)
        .create(
            &scope,
            &json!({
                "id": "legacy-attempt", "subject_user_id": "test-subject", "resource": "ledger",
                "policy_id": "legacy-policy", "granted": true, "authoritative": true,
            }),
        )
        .unwrap();
    let history = list_attempts(&graph, &scope, &json!({"limit":8})).unwrap();
    assert_eq!(history[0]["evaluation_mode"], "simulation");
    assert_eq!(history[0]["authoritative"], false);
    assert_eq!(history[0]["policy_ids"], json!(["legacy-policy"]));

    let now = i64::try_from(vimbai_common::clock::unix_seconds().unwrap()).unwrap();
    let authentication = AuthenticationEvidence::from_verified_identity(
        Actor::from_identity("owner".into()).unwrap(),
        Provenance::HostedAccessToken,
        now,
        now + 60,
    )
    .unwrap();
    let book =
        Book::from_tenancy(scope, "book", Organisation::from_tenancy(None).unwrap()).unwrap();
    let context = SecurityContext::from_admission(authentication, book, None, None, now).unwrap();
    assert_eq!(
        attempt_evidence(&graph, &context, "legacy-attempt", None, None),
        Err(StoreError::Conflict(
            "security.evidence.unsealed_historical_attempt".into()
        )),
    );
}
