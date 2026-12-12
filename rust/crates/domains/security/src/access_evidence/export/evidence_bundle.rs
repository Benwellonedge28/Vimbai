//! Assemble a scoped archived approval and its original receipt for export.

use std::num::NonZeroUsize;

use serde::{Deserialize, Serialize};
use serde_json::Value;
use vimbai_common::clock::unix_seconds;
use vimbai_store::{
    read::{field, refused},
    Graph, Records, StoreError,
};

use crate::{
    context::builder::SecurityContext, policies::versioning::snapshot::project_revision,
    zero_trust::POLICY_ARCHIVE,
};

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ApprovalEvidenceBundle {
    pub(super) archived_revision: Value,
}

impl ApprovalEvidenceBundle {
    pub fn from_json(source: &str, max_bytes: NonZeroUsize) -> Result<Self, StoreError> {
        if source.len() > max_bytes.get() {
            return Err(refused("approval evidence exceeds its byte budget"));
        }
        serde_json::from_str(source).map_err(|_| refused("invalid approval evidence bundle"))
    }
}

/// Call through the host's Book evidence-disclosure permission boundary.
pub fn export_approval(
    graph: &(impl Graph + ?Sized),
    context: &SecurityContext,
    policy_id: &str,
    archive_id: &str,
) -> Result<ApprovalEvidenceBundle, StoreError> {
    let now = unix_seconds()
        .and_then(|now| i64::try_from(now).ok())
        .ok_or_else(|| StoreError::Graph("trusted clock unavailable for evidence export".into()))?;
    context
        .require_current(now)
        .map_err(|_| refused("evidence disclosure authentication expired"))?;
    let row = Records::new(graph, POLICY_ARCHIVE).get(context.scope(), archive_id)?;
    if field(&row, "policy_id") != policy_id {
        return Err(StoreError::NotFound);
    }
    let archived_revision = project_revision(&row, policy_id)?;
    if archived_revision["approval"]["receipt"].is_null() {
        return Err(StoreError::NotFound);
    }
    Ok(ApprovalEvidenceBundle { archived_revision })
}
