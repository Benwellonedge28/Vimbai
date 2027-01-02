//! How much work a check took, read from its budget before and after. Reported as evidence; it never changes a result.

use vimbai_common::validation::WorkBudget;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WorkSpent {
    pub work: u64,
    pub peak_bytes: u64,
}

/// Runs `check` with `budget` and reports what it spent beside its result.
pub fn measured<T>(
    budget: &mut WorkBudget,
    check: impl FnOnce(&mut WorkBudget) -> T,
) -> (T, WorkSpent) {
    let before = budget.work_left();
    let result = check(budget);
    let spent = WorkSpent {
        work: before.saturating_sub(budget.work_left()),
        peak_bytes: budget.bytes_peak(),
    };
    (result, spent)
}

#[cfg(test)]
mod tests {
    use super::*;
    use vimbai_common::validation::WorkCost;

    #[test]
    fn the_work_a_check_spent_is_reported_and_its_result_is_unchanged() {
        let mut budget = WorkBudget::new(WorkCost {
            work: 100,
            bytes: 100,
        });
        let (result, spent) = measured(&mut budget, |inner| {
            inner.charge(WorkCost { work: 7, bytes: 3 }).map(|_| 42)
        });
        assert_eq!(result, Ok(42));
        assert_eq!(spent.work, 7);
        assert_eq!(spent.peak_bytes, 3);
    }
}
