//! Whether the history can be read whole: without the ledger's walk of its stamps, it cannot be called whole.

use crate::financial_diagnostics::diagnostic_result::FamilyOutcome;
use crate::financial_diagnostics::finding::Finding;
use crate::financial_integrity::evidence::Evidence;

pub fn detect(evidence: &Evidence) -> FamilyOutcome {
    match &evidence.chain {
        None => FamilyOutcome::Unavailable("the stamps were not walked".into()),
        Some(chain) if chain.entries_checked < evidence.journal.posted.len() => {
            FamilyOutcome::Ran(vec![Finding::seen(
                "incomplete_history",
                vec![],
                format!(
                    "the walk covered {} of {} entries",
                    chain.entries_checked,
                    evidence.journal.posted.len()
                ),
            )])
        }
        Some(_) => FamilyOutcome::Ran(Vec::new()),
    }
}
