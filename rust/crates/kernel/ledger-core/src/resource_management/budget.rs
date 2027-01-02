//! The work a caller allows a check, as Common's budget: work units and bytes, never a record count. Running out lowers how much was
//! covered; it never changes a value already worked out.

pub use vimbai_common::validation::{Cancellation, WorkBudget, WorkCost};

use crate::foundation::contracts::Coverage;
use crate::foundation::errors::LedgerError;

/// Runs `each` over `items` until the budget runs out, and reports what was covered with the values worked out so far.
pub fn over_budget<T, R>(
    items: &[T],
    each_costs: WorkCost,
    budget: &mut WorkBudget,
    mut each: impl FnMut(&T) -> R,
) -> (Vec<R>, Coverage) {
    let mut done = Vec::with_capacity(items.len());
    for item in items {
        if budget.charge_passing(each_costs).is_err() {
            break;
        }
        done.push(each(item));
    }
    let coverage = Coverage::of(done.len() as u64, items.len() as u64);
    (done, coverage)
}

/// A budget that ran out, as the kernel names it.
pub fn exhausted() -> LedgerError {
    LedgerError::BudgetExhausted
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn two_budgets_cover_differently_and_agree_on_every_value_both_worked_out() {
        let items: Vec<u64> = (1..=10).collect();
        let cost = WorkCost { work: 1, bytes: 1 };
        let mut small = WorkBudget::new(WorkCost {
            work: 4,
            bytes: 100,
        });
        let mut large = WorkBudget::new(WorkCost {
            work: 100,
            bytes: 100,
        });
        let (part, part_coverage) = over_budget(&items, cost, &mut small, |one| one * one);
        let (all, all_coverage) = over_budget(&items, cost, &mut large, |one| one * one);
        assert_eq!(part_coverage, Coverage::Partial { checked: 4, of: 10 });
        assert!(all_coverage.is_complete());
        assert_eq!(part[..], all[..4]);
    }
}
