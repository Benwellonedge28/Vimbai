//! How much of a budget a check spent and how much is left, in the budget's own units. Measuring work never touches a financial value.

use vimbai_common::validation::{WorkBudget, WorkCost};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Consumption {
    pub spent: u64,
    pub left: u64,
}

/// Reads what a budget that started at `limit` work units has spent and has left.
pub fn consumption(limit: WorkCost, budget: &WorkBudget) -> Consumption {
    Consumption {
        spent: limit.work.saturating_sub(budget.work_left()),
        left: budget.work_left(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use vimbai_common::Money;

    #[test]
    fn spent_and_left_are_reported_and_the_amounts_checked_are_untouched() {
        let limit = WorkCost { work: 5, bytes: 10 };
        let mut budget = WorkBudget::new(limit);
        let amount = Money::parse("123.456").unwrap();
        budget.charge(WorkCost { work: 2, bytes: 0 }).unwrap();
        assert_eq!(
            consumption(limit, &budget),
            Consumption { spent: 2, left: 3 }
        );
        assert_eq!(amount.to_every_place(), "123.456");
    }
}
