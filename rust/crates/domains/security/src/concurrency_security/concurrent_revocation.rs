//! Refuse to release a proof whose supporting reviewer admissions changed.

use vimbai_store::{
    journal_security::JournalSecurityGuard,
    BookScope, Graph, StoreError,
};

/// Native providers check the maker, authority and reviewers in one transaction.
/// Posting repeats that check in its own transaction after the proof is returned.
pub(crate) fn require_current_review(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    decision: &JournalSecurityGuard,
) -> Result<(), StoreError> {
    graph.store_check_hosted_journal_review(scope, decision)
}
