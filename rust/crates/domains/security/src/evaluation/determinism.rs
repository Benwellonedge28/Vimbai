//! Stable, serializable projection of the outcome of the protected evaluator.

use serde::Serialize;

use super::{DecisionReason, Obligation, ProtectedDecision, Verdict};

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct DecisionOutcome {
    pub verdict: Verdict,
    pub reason: Option<DecisionReason>,
    pub obligations: Vec<Obligation>,
}

impl From<&ProtectedDecision> for DecisionOutcome {
    fn from(decision: &ProtectedDecision) -> Self {
        let mut obligations = decision.obligations().to_vec();
        obligations.sort_unstable();
        obligations.dedup();
        Self {
            verdict: decision.verdict(),
            reason: decision.reason(),
            obligations,
        }
    }
}
