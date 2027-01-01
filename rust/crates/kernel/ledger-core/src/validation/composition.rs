//! A validation summary keeps each kind of check apart: structure, figures, period, policy and Book. A check that did not run is shown as
//! not run, and the summary is complete only when every kind ran and passed.

use crate::resource_management::validation_cost::CheckOutcome;

#[derive(Debug, PartialEq, Eq)]
pub struct Summary {
    pub parts: Vec<(&'static str, CheckOutcome)>,
}

impl Summary {
    pub fn complete(&self) -> bool {
        !self.parts.is_empty()
            && self
                .parts
                .iter()
                .all(|(_, one)| *one == CheckOutcome::Passed)
    }

    pub fn not_run(&self) -> Vec<&'static str> {
        self.parts
            .iter()
            .filter(|(_, one)| *one == CheckOutcome::NotRun)
            .map(|(name, _)| *name)
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_period_check_that_did_not_run_leaves_the_summary_incomplete() {
        let summary = Summary {
            parts: vec![
                ("structure", CheckOutcome::Passed),
                ("period", CheckOutcome::NotRun),
                ("figures", CheckOutcome::Passed),
            ],
        };
        assert!(!summary.complete());
        assert_eq!(summary.not_run(), vec!["period"]);
    }
}
