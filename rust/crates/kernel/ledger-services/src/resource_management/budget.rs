//! A budget for one read, in steps and bytes, from the shared work budget. No budget given is not an unlimited budget.

use vimbai_common::validation::{WorkBudget, WorkCost};

pub fn of(steps: u64, bytes: u64) -> WorkBudget {
    WorkBudget::new(WorkCost { work: steps, bytes })
}
