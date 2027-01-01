//! Corrections whose original is not in the journal. An original that could not be read is not called missing.

use crate::financial_diagnostics::diagnostic_result::FamilyOutcome;
use crate::financial_diagnostics::finding::Finding;
use crate::financial_integrity::evidence::Evidence;

pub fn detect(evidence: &Evidence) -> FamilyOutcome {
    let Some(corrections) = &evidence.corrections else {
        return FamilyOutcome::Unavailable("no corrections were given".into());
    };
    FamilyOutcome::Ran(
        corrections
            .iter()
            .filter(|(_, original)| {
                !evidence
                    .journal
                    .posted
                    .iter()
                    .any(|entry| entry.reference.id == *original)
            })
            .map(|(by, original)| {
                Finding::seen(
                    "orphaned_records",
                    vec![by.clone()],
                    format!("{by} corrects {original}, which is not in the journal"),
                )
            })
            .collect(),
    )
}
