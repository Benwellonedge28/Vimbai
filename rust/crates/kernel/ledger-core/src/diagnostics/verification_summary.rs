//! A summary of a verification: how many checks passed, failed and were not run, kept as three counts. It passes only when none failed
//! and none was left unrun.

use crate::resource_management::validation_cost::CheckOutcome;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Summary {
    pub passed: u64,
    pub failed: u64,
    pub not_run: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Overall {
    Passed,
    Failed,
    Incomplete,
}

impl Summary {
    pub fn of(outcomes: &[CheckOutcome]) -> Self {
        let count = |wanted: fn(&CheckOutcome) -> bool| {
            outcomes.iter().filter(|one| wanted(one)).count() as u64
        };
        Self {
            passed: count(|one| matches!(one, CheckOutcome::Passed)),
            failed: count(|one| matches!(one, CheckOutcome::Failed(_))),
            not_run: count(|one| matches!(one, CheckOutcome::NotRun)),
        }
    }

    /// A failure is a failure whatever else happened; otherwise anything unrun makes the whole incomplete.
    pub fn overall(self) -> Overall {
        if self.failed > 0 {
            Overall::Failed
        } else if self.not_run > 0 {
            Overall::Incomplete
        } else {
            Overall::Passed
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::foundation::errors::LedgerError;

    #[test]
    fn one_passed_one_not_run_and_one_failed_are_all_counted_and_nothing_is_called_a_pass() {
        let summary = Summary::of(&[
            CheckOutcome::Passed,
            CheckOutcome::NotRun,
            CheckOutcome::Failed(LedgerError::TooFewLines),
        ]);
        assert_eq!(
            summary,
            Summary {
                passed: 1,
                failed: 1,
                not_run: 1
            }
        );
        assert_eq!(summary.overall(), Overall::Failed);
        assert_eq!(
            Summary::of(&[CheckOutcome::Passed, CheckOutcome::NotRun]).overall(),
            Overall::Incomplete
        );
        assert_eq!(
            Summary::of(&[CheckOutcome::Passed]).overall(),
            Overall::Passed
        );
    }
}
