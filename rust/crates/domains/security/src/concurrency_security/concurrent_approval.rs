//! Check approval and reviewer revocation under the execution provider's transaction fence.

use vimbai_store::{
    journal_security::{JournalApprovalGuard, JournalSecurityGuard},
    BookScope, Graph, StoreError,
};

use super::concurrent_revocation;

pub(crate) fn verify_release(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    decision: JournalSecurityGuard,
    approval: JournalApprovalGuard,
) -> Result<(), StoreError> {
    let guarded = decision.with_workflow_approval(approval)?;
    concurrent_revocation::require_current_review(graph, scope, &guarded)
}
