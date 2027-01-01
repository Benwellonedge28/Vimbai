//! Validating many entries at once gives one result per entry, in order: passed, failed or not run. Mixed results are never summed up as
//! success.

use vimbai_common::validation::{WorkBudget, WorkCost};

use crate::invariants::double_entry::check_double_entry;
use crate::model::entry::Entry;
use crate::resource_management::validation_cost::CheckOutcome;

pub fn validate_many(
    entries: &[Entry],
    cost_each: WorkCost,
    budget: &mut WorkBudget,
) -> Vec<CheckOutcome> {
    entries
        .iter()
        .map(|one| {
            if budget.charge(cost_each).is_err() {
                return CheckOutcome::NotRun;
            }
            match check_double_entry(one) {
                Ok(()) => CheckOutcome::Passed,
                Err(why) => CheckOutcome::Failed(why),
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pass_fail_and_not_run_are_all_reported() {
        use crate::tests::{entry, line};
        let good = entry(
            "b",
            "e1",
            vec![line("1", "cash", "5", "0"), line("2", "sales", "0", "5")],
        );
        let bad = entry(
            "b",
            "e2",
            vec![line("1", "cash", "5", "0"), line("2", "sales", "0", "4")],
        );
        let mut budget = WorkBudget::new(WorkCost {
            work: 20,
            bytes: 20,
        });
        let out = validate_many(
            &[good.clone(), bad, good],
            WorkCost {
                work: 10,
                bytes: 10,
            },
            &mut budget,
        );
        assert_eq!(out[0], CheckOutcome::Passed);
        assert!(matches!(out[1], CheckOutcome::Failed(_)));
        assert_eq!(out[2], CheckOutcome::NotRun);
    }
}
