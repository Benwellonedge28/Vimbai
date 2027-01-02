//! A diagnosis: each family run, skipped or unavailable, and its findings. No findings means nothing was found only for families that
//! ran.

use std::collections::BTreeMap;

use crate::financial_diagnostics::finding::Finding;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FamilyOutcome {
    Ran(Vec<Finding>),
    Unavailable(String),
}

#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct DiagnosticResult {
    pub families: BTreeMap<&'static str, FamilyOutcome>,
}

impl DiagnosticResult {
    pub fn findings(&self) -> Vec<&Finding> {
        self.families
            .values()
            .filter_map(|outcome| match outcome {
                FamilyOutcome::Ran(found) => Some(found.iter()),
                FamilyOutcome::Unavailable(_) => None,
            })
            .flatten()
            .collect()
    }
}
