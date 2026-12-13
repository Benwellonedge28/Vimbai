//! Compatibility checks for archived attempts and request version selection.

use serde_json::json;

use super::{evidence_migration, version_negotiation::SimulationModel};

#[test]
fn historical_attempt_never_inherits_authority_from_its_stored_verdict() {
    let attempt = json!({"policy_id": "old-policy", "granted": true, "authoritative": true});
    let projected = evidence_migration::describe_simulation(&attempt);
    assert_eq!(projected["policy_ids"], json!(["old-policy"]));
    assert_eq!(projected["policy_revisions"], json!([]));
    assert_eq!(projected["policy_model"], "legacy");
    assert_eq!(projected["authoritative"], false);
}

#[test]
fn model_negotiation_accepts_published_versions_only() {
    assert_eq!(
        SimulationModel::from_request(&json!({})).unwrap(),
        SimulationModel::HistoricalFirstMatch
    );
    assert_eq!(
        SimulationModel::from_request(&json!({"policy_model": "all_applicable"})).unwrap(),
        SimulationModel::AllApplicable
    );
    assert!(SimulationModel::from_request(&json!({"policy_model": "future"})).is_err());
}
