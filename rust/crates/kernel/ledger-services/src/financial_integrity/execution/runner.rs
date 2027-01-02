//! Running a plan: each check in order, a check left not run when a check it needs did not pass, and everything left cancelled once
//! cancellation is asked for.

use std::collections::BTreeMap;

use crate::financial_integrity::check_catalogue::Check;
use crate::financial_integrity::check_status::Status;
use crate::financial_integrity::execution::plan::Plan;

pub fn run_plan(
    plan: &Plan,
    mut check: impl FnMut(Check) -> Status,
    cancelled: impl Fn() -> bool,
) -> BTreeMap<Check, Status> {
    let mut outcomes: BTreeMap<Check, Status> = BTreeMap::new();
    for one in &plan.order {
        if cancelled() {
            outcomes.insert(*one, Status::Cancelled);
            continue;
        }
        let unmet: Vec<&str> = one
            .needs()
            .iter()
            .filter(|needed| **needed != *one && !outcomes.get(needed).is_some_and(Status::passed))
            .map(|needed| needed.word())
            .collect();
        let status = if unmet.is_empty() {
            check(*one)
        } else {
            Status::NotRun(format!("it needs {} to pass first", unmet.join(" and ")))
        };
        outcomes.insert(*one, status);
    }
    outcomes
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::financial_integrity::execution::plan::plan;

    #[test]
    fn a_check_whose_prerequisite_failed_is_not_run() {
        let planned = plan(&[Check::JournalBalance].into_iter().collect());
        let outcomes = run_plan(
            &planned,
            |check| {
                if check == Check::JournalStructure {
                    Status::Fail(vec!["x".into()])
                } else {
                    Status::Pass
                }
            },
            || false,
        );
        assert!(matches!(
            outcomes[&Check::JournalBalance],
            Status::NotRun(_)
        ));
    }

    #[test]
    fn everything_after_cancellation_is_cancelled() {
        let planned = plan(&[Check::JournalBalance].into_iter().collect());
        let outcomes = run_plan(&planned, |_| Status::Pass, || true);
        assert!(outcomes.values().all(|status| *status == Status::Cancelled));
    }
}
