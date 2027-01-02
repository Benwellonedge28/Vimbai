//! A reconciliation's outcome in separate piles: matched, ambiguous, unmatched and not yet known. What is not known is never counted
//! as matched.

use crate::reconciliation::evidence::MatchEvidence;
use crate::reconciliation::matching::ambiguity::Ambiguity;

#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct ReconciliationOutcome {
    pub matched: Vec<MatchEvidence>,
    pub ambiguous: Vec<Ambiguity>,
    /// Rows that were looked for across the whole range and have no partner.
    pub unmatched: Vec<String>,
    /// Rows that could not be settled either way, because part of the range was not read.
    pub unknown: Vec<String>,
}

impl ReconciliationOutcome {
    pub fn placed(&self, id: &str) -> bool {
        self.matched
            .iter()
            .any(|found| found.left.0 == id || found.right.0 == id)
            || self
                .ambiguous
                .iter()
                .any(|tie| tie.row == id || tie.candidates.iter().any(|candidate| candidate == id))
            || self.unmatched.iter().any(|row| row == id)
            || self.unknown.iter().any(|row| row == id)
    }
}
