//! Running the mandatory checks within a budget: each is run in order while there is room, and any left over is reported as not run,
//! never skipped as though optional. A run with a check not run is incomplete, not passed.

use vimbai_common::validation::{WorkBudget, WorkCost};

use crate::foundation::errors::LedgerError;

/// One mandatory check: its name, what it costs and the check itself.
pub type MandatoryCheck<'a> = (
    &'static str,
    WorkCost,
    &'a dyn Fn() -> Result<(), LedgerError>,
);

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CheckOutcome {
    Passed,
    Failed(LedgerError),
    NotRun,
}

pub fn run_mandatory(
    checks: &[MandatoryCheck<'_>],
    budget: &mut WorkBudget,
) -> Vec<(&'static str, CheckOutcome)> {
    checks
        .iter()
        .map(|(name, cost, check)| {
            let outcome = if budget.charge_passing(*cost).is_err() {
                CheckOutcome::NotRun
            } else {
                match check() {
                    Ok(()) => CheckOutcome::Passed,
                    Err(error) => CheckOutcome::Failed(error),
                }
            };
            (*name, outcome)
        })
        .collect()
}

/// True only when every check ran and passed.
pub fn all_passed(outcomes: &[(&'static str, CheckOutcome)]) -> bool {
    outcomes.iter().all(|(_, one)| *one == CheckOutcome::Passed)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn with_room_for_two_of_three_checks_the_third_is_not_run_and_the_whole_has_not_passed() {
        let cost = WorkCost { work: 1, bytes: 0 };
        let pass = || Ok(());
        let checks: [MandatoryCheck<'_>; 3] =
            [("A", cost, &pass), ("B", cost, &pass), ("C", cost, &pass)];
        let mut budget = WorkBudget::new(WorkCost { work: 2, bytes: 0 });
        let outcomes = run_mandatory(&checks, &mut budget);
        assert_eq!(outcomes[2], ("C", CheckOutcome::NotRun));
        assert!(!all_passed(&outcomes));
    }
}
