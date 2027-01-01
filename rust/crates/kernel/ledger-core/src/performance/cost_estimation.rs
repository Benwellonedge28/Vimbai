//! An estimate of what a check will cost before it runs, so a caller can set a budget. An estimate is advice: the budget, not the
//! estimate, stops the work.

use vimbai_common::validation::WorkCost;

/// Roughly what walking `entries` with `lines_each` lines costs.
pub fn estimate_walk(entries: u64, lines_each: u64) -> WorkCost {
    WorkCost {
        work: entries.saturating_mul(10 + 5 * lines_each),
        bytes: entries.saturating_mul(200 + 100 * lines_each),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_longer_history_is_estimated_to_cost_more_and_a_huge_one_does_not_wrap() {
        assert!(estimate_walk(100, 2).work > estimate_walk(10, 2).work);
        assert_eq!(estimate_walk(u64::MAX, 2).work, u64::MAX);
    }
}
