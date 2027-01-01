//! Bytes held while reading, charged and given back.

use vimbai_common::validation::{WorkBudget, WorkCost};

use crate::resource_management::exhaustion::Exhausted;

pub fn hold(budget: &mut WorkBudget, bytes: u64, at: usize) -> Result<(), Exhausted> {
    budget
        .charge(WorkCost { work: 0, bytes })
        .map_err(|_| Exhausted::Bytes { after: at })
}
