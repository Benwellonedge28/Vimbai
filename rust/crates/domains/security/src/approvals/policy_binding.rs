//! Bind a proposal lookup to the authorized Book and requested policy.

use serde_json::Value;
use vimbai_store::{read::field, BookScope, Graph, Records, StoreError, ACCESS_POLICY_PROPOSAL};

pub(super) fn scoped_proposal(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    policy_id: &str,
    proposal_id: &str,
) -> Result<Value, StoreError> {
    let proposal = Records::new(graph, ACCESS_POLICY_PROPOSAL).get(scope, proposal_id)?;
    if field(&proposal, "policy_id") != policy_id {
        return Err(StoreError::NotFound);
    }
    Ok(proposal)
}
