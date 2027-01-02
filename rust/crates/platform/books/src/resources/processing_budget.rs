//! The processing budget for one operation on a Book. Work that would go past it stops with a clear message, and what was
//! done before the stop is reported as a partial result, not lost and not passed off as complete.

use super::Budget;
use crate::errors::BookError;

/// Run items in order while the budget lasts. Returns the items done and, if it stopped, why.
pub fn run<T: Clone>(budget: &mut Budget, items: &[(T, u64)]) -> (Vec<T>, Option<BookError>) {
    let mut done = Vec::new();
    for (item, cost) in items {
        if let Err(error) = budget.take(*cost, "processing") {
            return (done, Some(error));
        }
        done.push(item.clone());
    }
    (done, None)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn work_past_the_processing_budget_stops_with_a_partial_result() {
        let mut budget = Budget::new(5);
        let (done, stopped) = run(&mut budget, &[("a", 2), ("b", 2), ("c", 2)]);
        assert_eq!(done, ["a", "b"]);
        assert!(matches!(stopped, Some(BookError::BudgetExceeded(_))));
    }
}
