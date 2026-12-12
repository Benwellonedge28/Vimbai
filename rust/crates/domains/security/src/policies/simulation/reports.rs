//! Present a deterministic comparison without issuing an executable decision.

use serde::Serialize;

use crate::{
    evaluation::DecisionOutcome,
    risk::{evidence, Assessment},
};

use super::impact::Impact;

#[derive(Debug, Eq, PartialEq, Serialize)]
pub struct ScenarioResult {
    pub label: String,
    pub before: DecisionOutcome,
    pub after: DecisionOutcome,
    pub impact: Impact,
    pub risk: Assessment,
}

#[derive(Debug, Eq, PartialEq, Serialize)]
pub struct ComparisonReport {
    pub(super) book_id: String,
    pub(super) organisation_id: Option<String>,
    pub(super) current_revision: String,
    pub(super) successor_revision: String,
    pub(super) evaluated_at_micros: i64,
    pub(super) scenarios: Vec<ScenarioResult>,
}

impl ComparisonReport {
    /// Retain this fingerprint separately to detect changes to the redacted preview.
    pub fn review_fingerprint(&self) -> Result<String, serde_json::Error> {
        evidence::fingerprint(self)
    }

    pub fn scenarios(&self) -> &[ScenarioResult] {
        &self.scenarios
    }

    pub fn current_revision(&self) -> &str {
        &self.current_revision
    }

    pub fn successor_revision(&self) -> &str {
        &self.successor_revision
    }
}
