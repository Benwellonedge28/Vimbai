//! Atomically archive the previous policy and activate its successor.

use serde_json::{json, Value};
use vimbai_store::{
    read::{field, flag, refused},
    BookScope, Graph, Records, RevisionGuard, StoreError,
};

use crate::policies::{
    model::policy_answer,
    versioning::revision::{policy_revision, stamp_revision},
};
use crate::{
    access_evidence::integrity::{
        digest_contract::previous_policy_digest, signature_contract as receipt,
    },
    approvals::ApprovalEvidence,
    zero_trust::{POLICY, POLICY_ARCHIVE},
};

pub(crate) struct PolicyChange {
    pub(crate) active: Value,
    pub(crate) receipt: Option<Value>,
}

pub(crate) fn revise_policy(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    policy_id: &str,
    request: &Value,
    mut patch: Value,
    approval: Option<ApprovalEvidence<'_>>,
) -> Result<PolicyChange, StoreError> {
    let records = Records::new(graph, POLICY);
    let previous = records.get(scope, policy_id)?;
    if flag(&previous, "retired") {
        return Err(StoreError::NotFound);
    }
    if flag(&previous, "approval_required") && approval.is_none() {
        return Err(StoreError::Forbidden(
            "this policy change requires a separate approval".into(),
        ));
    }
    if approval.is_none()
        && (request.get("approval_required").is_some() || request.get("approval_quorum").is_some())
    {
        return Err(refused(
            "use a require_approval proposal to enable policy approval",
        ));
    }
    if let Some(expected) = request.get("expected_revision") {
        let expected = expected
            .as_str()
            .filter(|token| !token.is_empty())
            .ok_or_else(|| refused("expected_revision must be a non-empty revision token"))?;
        if expected != policy_revision(&previous) {
            return Err(StoreError::Conflict("policy revision changed".into()));
        }
    }
    stamp_revision(&mut patch, scope);
    let mut archive = json!({
        "id": vimbai_common::ids::service_id(),
        "policy_id": policy_id,
        "revision": policy_revision(&previous),
        "successor": field(&patch, "revision"),
        "archived_by": scope.user_id,
        "archived_at": field(&patch, "revision_recorded_at"),
        "snapshot": previous.to_string(),
    });
    let deadline = approval.as_ref().map(|evidence| evidence.expires_at);
    let signed = if let Some(evidence) = approval {
        archive["proposal_id"] = json!(evidence.proposal_id);
        archive["proposal_digest"] = json!(evidence.digest);
        archive["proposed_by"] = json!(evidence.proposed_by);
        archive["reviewers"] = json!(evidence.reviewers);
        archive["approval_quorum"] = json!(evidence.quorum);
        archive["approval_expires_at"] = json!(evidence.expires_at);

        let mut resulting = previous.clone();
        resulting
            .as_object_mut()
            .ok_or_else(|| StoreError::Graph("invalid stored Book policy".into()))?
            .extend(
                patch
                    .as_object()
                    .ok_or_else(|| StoreError::Graph("invalid Book policy patch".into()))?
                    .clone(),
            );
        let previous_digest = previous_policy_digest(&policy_answer(&previous));
        let receipt = evidence.signer.sign(&json!({
            "kind": receipt::RECEIPT_KIND,
            "book_id": scope.book_id,
            "policy_id": policy_id,
            "archive_id": archive["id"],
            "previous_revision": archive["revision"],
            "previous_policy_sha256": previous_digest,
            "revision": archive["successor"],
            "proposal_id": evidence.proposal_id,
            "proposal_digest": evidence.digest,
            "proposed_by": evidence.proposed_by,
            "approved_by": scope.user_id,
            "reviewers": evidence.reviewers,
            "quorum": evidence.quorum,
            "expires_at": evidence.expires_at,
            "recorded_at": archive["archived_at"],
            "retired": flag(&resulting, "retired"),
            "policy": policy_answer(&resulting),
        }))?;
        archive["signed_receipt"] = json!(receipt.to_string());
        Some(receipt)
    } else {
        None
    };
    let active = records.archive_revision_guarded(
        scope,
        policy_id,
        RevisionGuard {
            expected_revision: field(&previous, "revision"),
            expires_at_unix_seconds: deadline,
        },
        &patch,
        POLICY_ARCHIVE,
        &archive,
    )?;
    Ok(PolicyChange {
        active,
        receipt: signed,
    })
}
