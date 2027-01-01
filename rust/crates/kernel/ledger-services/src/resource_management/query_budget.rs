//! Rows scanned and rows returned are limited apart; a scan that ran out found some, not none.

pub struct QueryBudget {
    pub scan: usize,
    pub rows: usize,
}

pub fn within(budget: &QueryBudget, scanned: usize, returned: usize) -> bool {
    scanned <= budget.scan && returned <= budget.rows
}
