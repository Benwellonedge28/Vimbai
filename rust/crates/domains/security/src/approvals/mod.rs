//! Maker/checker proposals and their atomic policy activation.
#![forbid(unsafe_code)]

mod distinct_approvers;
mod evidence;
mod expiration;
mod invalidation;
mod maker_checker;
mod policy_binding;
mod quorum_policy;
mod requirements;
mod separation_of_duties;
mod transaction_binding;
mod verification;

pub(crate) use evidence::ApprovalEvidence;
pub use expiration::DEFAULT_LIFETIME_SECONDS;
pub(crate) use quorum_policy::quorum;

use crate::{
    access_evidence::integrity::signature_contract::ApprovalSigner,
    policies::{
        lifecycle::activation::revise_policy, model::policy_answer,
        versioning::revision::policy_revision,
    },
    zero_trust::POLICY,
};
use policy_binding::scoped_proposal;
use serde_json::{json, Value};
use transaction_binding::digest;
use verification::proposal_change;
use vimbai_common::ids::service_id;
use vimbai_store::{
    read::{field, flag, refused},
    BookScope, Graph, Records, RevisionGuard, StoreError, ACCESS_POLICY_APPROVAL_VOTE,
    ACCESS_POLICY_PROPOSAL,
};

/// Store a proposal tied to the supplied policy revision. The active policy is untouched.
pub fn propose(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    policy_id: &str,
    payload: &Value,
) -> Result<Value, StoreError> {
    propose_with_lifetime(graph, scope, policy_id, payload, DEFAULT_LIFETIME_SECONDS)
}

/// Store a proposal with a server-calculated deadline based on deployment policy.
pub fn propose_with_lifetime(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    policy_id: &str,
    payload: &Value,
    lifetime_seconds: u64,
) -> Result<Value, StoreError> {
    let expires_at = expiration::deadline(lifetime_seconds)?;
    store_proposal(graph, scope, policy_id, payload, expires_at)
}

fn store_proposal(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    policy_id: &str,
    payload: &Value,
    expires_at: u64,
) -> Result<Value, StoreError> {
    let expected = field(payload, "expected_revision");
    if expected.is_empty() {
        return Err(refused("expected_revision is required"));
    }
    let head = Records::new(graph, POLICY).get(scope, policy_id)?;
    if flag(&head, "retired") {
        return Err(StoreError::NotFound);
    }
    if policy_revision(&head) != expected {
        return Err(StoreError::Conflict("policy revision changed".into()));
    }
    let operation = field(payload, "operation");
    let (quorum_at_proposal, patch) = requirements::proposed_patch(&head, policy_id, payload)?;
    let mut proposal = json!({
        "id": service_id(),
        "policy_id": policy_id,
        "expected_revision": expected,
        "proposed_by": scope.user_id,
        "operation": operation,
        "patch": patch.to_string(),
        "expires_at": expires_at,
        "quorum": quorum_at_proposal,
        "reviewers": [],
        "revision": service_id(),
    });
    proposal["digest"] = json!(digest(scope, &proposal));
    let proposal = Records::new(graph, ACCESS_POLICY_PROPOSAL).create(scope, &proposal)?;
    proposal_answer(scope, &proposal)
}

/// Return the stored proposal so a reviewer can inspect the exact terms independently.
pub fn read_proposal(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    policy_id: &str,
    proposal_id: &str,
) -> Result<Value, StoreError> {
    proposal_answer(
        scope,
        &scoped_proposal(graph, scope, policy_id, proposal_id)?,
    )
}

fn proposal_answer(scope: &BookScope, proposal: &Value) -> Result<Value, StoreError> {
    Ok(json!({
        "id": field(proposal, "id"),
        "policy_id": field(proposal, "policy_id"),
        "expected_revision": field(proposal, "expected_revision"),
        "proposed_by": field(proposal, "proposed_by"),
        "operation": field(proposal, "operation"),
        "change": proposal_change(scope, proposal)?,
        "digest": field(proposal, "digest"),
        "expires_at": proposal.get("expires_at"),
        "quorum": proposal.get("quorum"),
        "reviewers": proposal.get("reviewers"),
    }))
}

/// Approve the named proposal as a different administrator and activate exactly its stored terms.
pub fn approve(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    policy_id: &str,
    proposal_id: &str,
    request: &Value,
    signer: &ApprovalSigner,
) -> Result<Value, StoreError> {
    let proposal = scoped_proposal(graph, scope, policy_id, proposal_id)?;
    let proposed_by = maker_checker::require_reviewer(scope, &proposal)?;
    verification::require_review_digest(&proposal, request)?;
    let recorded = field(&proposal, "digest");
    let patch = proposal_change(scope, &proposal)?;
    let expires_at = expiration::require_current(&proposal)?;

    let expected = field(&proposal, "expected_revision");
    let current = Records::new(graph, POLICY).get(scope, policy_id)?;
    invalidation::require_current(&current, expected)?;
    let required = quorum(&proposal, "quorum", 0)?;
    if required == 0 {
        return Err(StoreError::Graph("proposal has no approval quorum".into()));
    }
    let (reviewers, new_vote) = distinct_approvers::review_roster(scope, &proposal, required)?;
    if new_vote {
        record_vote(graph, scope, &proposal, &reviewers, expires_at)?;
    }
    if reviewers.len() < required {
        return Ok(json!({
            "proposal_id": proposal_id,
            "activated": false,
            "quorum": required,
            "reviewers": reviewers,
        }));
    }
    let change = revise_policy(
        graph,
        scope,
        policy_id,
        &json!({"expected_revision": expected}),
        patch,
        Some(ApprovalEvidence {
            proposal_id,
            digest: recorded,
            proposed_by,
            reviewers: &reviewers,
            quorum: required,
            expires_at,
            signer,
        }),
    )?;
    Ok(json!({
        "proposal_id": proposal_id,
        "activated": true,
        "revision": policy_revision(&change.active),
        "approved_by": scope.user_id,
        "reviewers": reviewers,
        "quorum": required,
        "receipt": change.receipt,
        "retired": flag(&change.active, "retired"),
        "policy": policy_answer(&change.active),
    }))
}

fn record_vote(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    proposal: &Value,
    reviewers: &[String],
    expires_at: u64,
) -> Result<(), StoreError> {
    let proposal_id = field(proposal, "id");
    let expected_roster = field(proposal, "revision");
    Records::new(graph, ACCESS_POLICY_PROPOSAL).archive_revision_guarded(
        scope,
        proposal_id,
        RevisionGuard {
            expected_revision: expected_roster,
            expires_at_unix_seconds: Some(expires_at),
        },
        &json!({"reviewers": reviewers, "revision": service_id()}),
        ACCESS_POLICY_APPROVAL_VOTE,
        &json!({
            "id": service_id(),
            "proposal_id": proposal_id,
            "proposal_digest": field(proposal, "digest"),
            "reviewer": scope.user_id,
            "expires_at": expires_at,
        }),
    )?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::zero_trust::{
        access_policies_held, delete_policy, policy_history, set_access_policy,
    };
    use vimbai_common::clock::unix_seconds;
    use vimbai_store::{dump::Dump, sqlite::SqliteGraph};

    #[test]
    fn transferred_proposal_can_enable_approval_and_retirement_requires_a_new_approval() {
        let source = SqliteGraph::in_memory().unwrap();
        let maker = BookScope::new("maker", "book");
        let checker = BookScope::new("checker", "book");
        let unrelated = BookScope::new("checker", "unrelated");
        let first = set_access_policy(
            &source,
            &maker,
            &json!({
                "id": "policy", "resource": "ledger"
            }),
        )
        .unwrap();
        let pending = propose(
            &source,
            &maker,
            "policy",
            &json!({
                "expected_revision": first["revision"], "operation": "require_approval"
            }),
        )
        .unwrap();
        let target = SqliteGraph::in_memory().unwrap();
        Dump::take(&source, 20).unwrap().restore(&target).unwrap();
        let id = field(&pending, "id");
        assert!(matches!(
            read_proposal(&target, &unrelated, "policy", id),
            Err(StoreError::NotFound)
        ));
        let proof = json!({"digest": pending["digest"]});
        let approved = approve(
            &target,
            &checker,
            "policy",
            id,
            &proof,
            &ApprovalSigner::fixture(),
        )
        .unwrap();
        assert_eq!(approved["policy"]["approval_required"], true);
        assert!(matches!(
            delete_policy(&target, &maker, "policy"),
            Err(StoreError::Forbidden(_))
        ));

        let retirement = propose(
            &target,
            &maker,
            "policy",
            &json!({
                "expected_revision": approved["revision"], "operation": "retire"
            }),
        )
        .unwrap();
        let receipt = approve(
            &target,
            &checker,
            "policy",
            field(&retirement, "id"),
            &json!({
                "digest": retirement["digest"]
            }),
            &ApprovalSigner::fixture(),
        )
        .unwrap();
        assert_eq!(receipt["retired"], true);
        assert_eq!(access_policies_held(&target, &maker).unwrap(), json!([]));
        let revisions = policy_history(&target, &maker, "policy", 5).unwrap();
        assert_eq!(revisions.as_array().unwrap().len(), 2);

        use crate::{
            access_evidence::{
                export::{
                    evidence_bundle::{export_approval, ApprovalEvidenceBundle},
                    verification::verify_bundle,
                },
                identifiers::ApprovalScope,
            },
            context::{
                actor::Actor, authentication_evidence::AuthenticationEvidence, book::Book,
                builder::SecurityContext, organisation::Organisation, provenance::Provenance,
            },
        };
        use p256::{ecdsa::SigningKey, pkcs8::EncodePublicKey};
        use std::num::NonZeroUsize;

        let now = unix_seconds().unwrap() as i64;
        let authentication = AuthenticationEvidence::from_verified_identity(
            Actor::from_identity(checker.user_id.clone()).unwrap(),
            Provenance::HostedAccessToken,
            now,
            now + 60,
        )
        .unwrap();
        let book = Book::from_tenancy(
            checker.clone(),
            &checker.book_id,
            Organisation::from_tenancy(None).unwrap(),
        )
        .unwrap();
        let context =
            SecurityContext::from_admission(authentication, book, None, None, now).unwrap();
        let archive_id = field(&revisions[0], "id");
        let bundle = export_approval(&target, &context, "policy", archive_id).unwrap();
        let fixture = SigningKey::from_slice(&[42; 32]).unwrap();
        let public = fixture.verifying_key().to_public_key_der().unwrap();
        let expected = || ApprovalScope {
            book_id: &checker.book_id,
            policy_id: "policy",
            archive_id,
        };
        let verified = verify_bundle(&bundle, expected(), public.as_bytes()).unwrap();
        assert_eq!(verified.summary()["archive_id"], archive_id);
        assert!(verified.summary().get("reviewers").is_none());

        let mut tampered = serde_json::to_value(&bundle).unwrap();
        tampered["archived_revision"]["policy"]["resource"] = json!("different-resource");
        let tampered = ApprovalEvidenceBundle::from_json(
            &tampered.to_string(),
            NonZeroUsize::new(50_000).unwrap(),
        )
        .unwrap();
        assert!(verify_bundle(&tampered, expected(), public.as_bytes()).is_err());
        assert!(revisions
            .as_array()
            .unwrap()
            .iter()
            .any(|row| row["approval"]["proposal_id"] == retirement["id"]));
        let recovered = SqliteGraph::in_memory().unwrap();
        Dump::take(&target, 20)
            .unwrap()
            .restore(&recovered)
            .unwrap();
        let restored = policy_history(&recovered, &maker, "policy", 5).unwrap();
        let archived = restored
            .as_array()
            .unwrap()
            .iter()
            .find(|row| row["approval"]["proposal_id"] == retirement["id"])
            .unwrap();
        assert_eq!(archived["approval"]["receipt"], receipt["receipt"]);
    }

    #[test]
    fn quorum_counts_distinct_reviewers_and_applies_threshold_changes_using_the_old_quorum() {
        let graph = SqliteGraph::in_memory().unwrap();
        let maker = BookScope::new("maker", "book");
        let first = BookScope::new("first", "book");
        let second = BookScope::new("second", "book");
        let current = set_access_policy(&graph, &maker, &json!({
            "id": "policy", "resource": "ledger", "approval_required": true, "approval_quorum": 2,
        })).unwrap();
        let pending = propose(&graph, &maker, "policy", &json!({
            "expected_revision": current["revision"], "operation": "set_quorum", "approval_quorum": 1,
        })).unwrap();
        let id = field(&pending, "id");
        let proof = json!({"digest": pending["digest"]});
        let first_vote = approve(
            &graph,
            &first,
            "policy",
            id,
            &proof,
            &ApprovalSigner::fixture(),
        )
        .unwrap();
        assert_eq!(first_vote["activated"], false);
        assert_eq!(first_vote["reviewers"], json!(["first"]));
        assert_eq!(
            approve(
                &graph,
                &first,
                "policy",
                id,
                &proof,
                &ApprovalSigner::fixture()
            )
            .unwrap(),
            first_vote
        );
        assert_eq!(
            access_policies_held(&graph, &maker).unwrap()[0]["approval_quorum"],
            2
        );
        let active = approve(
            &graph,
            &second,
            "policy",
            id,
            &proof,
            &ApprovalSigner::fixture(),
        )
        .unwrap();
        assert_eq!(active["activated"], true);
        assert_eq!(active["policy"]["approval_quorum"], 1);
        let history = policy_history(&graph, &maker, "policy", 5).unwrap();
        assert_eq!(
            history[0]["approval"]["reviewers"],
            json!(["first", "second"])
        );
        assert_eq!(history[0]["approval"]["quorum"], 2);
        let votes = Records::new(&graph, ACCESS_POLICY_APPROVAL_VOTE)
            .list(&maker, 5)
            .unwrap();
        assert_eq!(votes.len(), 2);
    }

    #[test]
    fn expired_proposal_cannot_add_a_vote_or_change_the_policy() {
        let graph = SqliteGraph::in_memory().unwrap();
        let maker = BookScope::new("maker", "book");
        let checker = BookScope::new("checker", "book");
        let current = set_access_policy(
            &graph,
            &maker,
            &json!({
                "id": "policy", "resource": "ledger", "approval_required": true,
            }),
        )
        .unwrap();
        let proposal = store_proposal(
            &graph,
            &maker,
            "policy",
            &json!({
                "expected_revision": current["revision"], "operation": "retire",
            }),
            unix_seconds().unwrap().saturating_sub(1),
        )
        .unwrap();
        let result = approve(
            &graph,
            &checker,
            "policy",
            field(&proposal, "id"),
            &json!({
                "digest": proposal["digest"],
            }),
            &ApprovalSigner::fixture(),
        );
        assert!(matches!(result, Err(StoreError::Conflict(_))));
        assert_eq!(
            access_policies_held(&graph, &maker).unwrap()[0]["revision"],
            current["revision"]
        );
        assert_eq!(
            policy_history(&graph, &maker, "policy", 5).unwrap(),
            json!([])
        );
        assert!(Records::new(&graph, ACCESS_POLICY_APPROVAL_VOTE)
            .list(&maker, 5)
            .unwrap()
            .is_empty());
    }
}
