//! Confirm existing durable evidence before reporting a successful offline effect.

use serde_json::Value;
use vimbai_store::{journal_security::JournalSecurityGuard, BookScope, Graph, StoreError};

use super::{conflict_evidence, verification};

pub fn require_committed(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    guard: &JournalSecurityGuard,
    reported: &Value,
) -> Result<(), StoreError> {
    let observed = graph
        .store_recover_protected_journal(scope, guard)?
        .ok_or_else(conflict_evidence::missing_commit)?;
    verification::same_effect(scope, reported, &observed)
}
