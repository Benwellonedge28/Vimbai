//! Verify receipt signature, scope, policy content, proposal binding and quorum.

use serde_json::Value;

use vimbai_store::{read::refused, StoreError};

use crate::access_evidence::{
    identifiers::ApprovalScope, integrity::verification::verify_receipt, policy_revision,
    transaction_binding,
};

use super::evidence_bundle::ApprovalEvidenceBundle;

pub struct VerifiedApproval {
    pub(super) document: Value,
}

/// Use a receipt verification key obtained independently of the bundle.
pub fn verify_bundle(
    bundle: &ApprovalEvidenceBundle,
    expected: ApprovalScope<'_>,
    trusted_receipt_key: &[u8],
) -> Result<VerifiedApproval, StoreError> {
    let archived = &bundle.archived_revision;
    if archived["id"].as_str() != Some(expected.archive_id)
        || archived["policy_id"].as_str() != Some(expected.policy_id)
    {
        return Err(refused("approval evidence is outside the expected scope"));
    }
    let document = verify_receipt(trusted_receipt_key, &archived["approval"]["receipt"])?;
    expected.require_signed_scope(&document)?;
    policy_revision::require_revision(archived, &document)?;
    transaction_binding::require_bound_approval(archived, &document)?;
    Ok(VerifiedApproval { document })
}
