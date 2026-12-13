//! Advisory findings derived from an evaluated policy comparison.

use serde::Serialize;

use super::Indicator;

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Severity {
    NoFinding,
    Review,
    PriorityReview,
    EvaluationIncomplete,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct Assessment {
    pub(super) severity: Severity,
    pub(super) indicators: Vec<Indicator>,
}

impl Assessment {
    pub fn severity(&self) -> Severity {
        self.severity
    }

    pub fn indicators(&self) -> &[Indicator] {
        &self.indicators
    }
}
