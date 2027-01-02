//! A verification report: each required check with its own result and what it covered. It is never reduced to one yes or no.

use crate::resource_management::validation_cost::CheckOutcome;

#[derive(Debug, PartialEq, Eq)]
pub struct CheckLine {
    pub check: &'static str,
    pub outcome: CheckOutcome,
    pub covered_through: Option<u64>,
}

#[derive(Debug, PartialEq, Eq)]
pub struct VerificationReport {
    pub lines: Vec<CheckLine>,
}

impl VerificationReport {
    pub fn not_run(&self) -> Vec<&'static str> {
        self.lines
            .iter()
            .filter(|one| one.outcome == CheckOutcome::NotRun)
            .map(|one| one.check)
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_report_keeps_each_check_and_names_those_not_run() {
        let report = VerificationReport {
            lines: vec![
                CheckLine {
                    check: "chain",
                    outcome: CheckOutcome::Passed,
                    covered_through: Some(40),
                },
                CheckLine {
                    check: "balances",
                    outcome: CheckOutcome::NotRun,
                    covered_through: None,
                },
            ],
        };
        assert_eq!(report.not_run(), vec!["balances"]);
        assert_eq!(report.lines.len(), 2);
    }
}
