//! Verify that recorded proposal metadata agrees with the signed approval.

use std::collections::BTreeSet;

use serde_json::Value;
use vimbai_store::{
    read::{field, refused},
    StoreError,
};

use crate::policies::versioning::epoch::validate_revision;

pub(crate) fn require_bound_approval(archived: &Value, document: &Value) -> Result<(), StoreError> {
    let invalid = || refused("approval evidence does not match the recorded decision");
    let approval = &archived["approval"];
    let proposer = field(document, "proposed_by");
    let actor = field(document, "approved_by");
    let proposal = field(document, "proposal_id");
    let digest = field(document, "proposal_digest");
    let signed_reviewers = document["reviewers"].as_array().ok_or_else(invalid)?;
    let quorum = document["quorum"]
        .as_u64()
        .filter(|quorum| *quorum > 0)
        .ok_or_else(invalid)?;
    if proposer.is_empty()
        || actor.is_empty()
        || proposal.is_empty()
        || field(archived, "archived_by") != actor
        || field(archived, "archived_at").is_empty()
        || archived["archived_at"] != document["recorded_at"]
        || proposal != field(approval, "proposal_id")
        || digest != field(approval, "digest")
        || proposer != field(approval, "proposed_by")
        || actor != field(approval, "approved_by")
        || approval["reviewers"] != document["reviewers"]
        || approval["quorum"] != document["quorum"]
        || approval["expires_at"] != document["expires_at"]
        || document["expires_at"].as_u64().is_none()
    {
        return Err(invalid());
    }
    validate_revision(digest)?;
    let mut reviewers = BTreeSet::new();
    for reviewer in signed_reviewers {
        let reviewer = reviewer.as_str().ok_or_else(invalid)?;
        if reviewer.is_empty() || reviewer == proposer || !reviewers.insert(reviewer) {
            return Err(invalid());
        }
    }
    if !reviewers.contains(actor) || u64::try_from(reviewers.len()).ok() != Some(quorum) {
        return Err(invalid());
    }
    Ok(())
}
