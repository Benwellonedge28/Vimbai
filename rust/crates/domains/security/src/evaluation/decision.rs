//! A simulated decision has only explanation and response operations.

use super::explanation;
use crate::access_evidence::reason_codes::SimulationReason;

pub(super) struct SimulationDecision(Vec<SimulationReason>);

impl SimulationDecision {
    pub(super) fn new(reasons: Vec<SimulationReason>) -> Self {
        Self(reasons)
    }

    pub(super) fn granted(&self) -> bool {
        self.0.is_empty()
    }

    pub(super) fn reasons(&self) -> &[SimulationReason] {
        &self.0
    }

    pub(super) fn explanation(&self) -> String {
        explanation::render(&self.0)
    }
}

use crate::context::transaction_context::TransactionContext;

use super::obligations::Obligation;

#[derive(Clone, Copy, Debug, Eq, PartialEq, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Verdict {
    Permit,
    Deny,
    ApprovalRequired,
    StepUpRequired,
    Indeterminate,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum DecisionReason {
    BaselinePermissionMissing,
    BookPolicyMissing,
    BookRestriction,
    AttributeDeny,
    AttributeGrantMissing,
    InvalidEvidence,
    EvaluationBudgetExhausted,
}

pub struct ProtectedDecision {
    pub(crate) binding: TransactionContext,
    pub(crate) resource_type: String,
    pub(super) verdict: Verdict,
    pub(super) reason: Option<DecisionReason>,
    pub(super) obligations: Vec<Obligation>,
}

impl ProtectedDecision {
    pub fn verdict(&self) -> Verdict {
        self.verdict
    }

    pub fn reason(&self) -> Option<DecisionReason> {
        self.reason
    }

    pub fn obligations(&self) -> &[Obligation] {
        &self.obligations
    }
}
