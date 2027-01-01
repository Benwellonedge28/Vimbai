//! A run's outcome: each check's status, the grade asked for and the grade earned, side by side.

use std::collections::BTreeMap;

use crate::financial_integrity::check_catalogue::Check;
use crate::financial_integrity::check_status::Status;
use crate::financial_integrity::findings::finding::Finding;
use crate::foundation::results::Grade;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IntegrityResult {
    pub outcomes: BTreeMap<Check, Status>,
    pub requested: Grade,
    pub achieved: Grade,
    pub findings: Vec<Finding>,
}

impl IntegrityResult {
    pub fn failed(&self) -> Vec<Check> {
        self.outcomes
            .iter()
            .filter(|(_, status)| matches!(status, Status::Fail(_)))
            .map(|(check, _)| *check)
            .collect()
    }
}
