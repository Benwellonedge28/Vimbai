//! Streaming a query's rows within a budget; a stream cut short by the budget or a stop says so.

use crate::queries::result::Row;
use crate::queries::streaming::completion::Ended;

pub fn stream(
    rows: &[Row],
    budget: usize,
    stop: impl Fn() -> bool,
    mut send: impl FnMut(&Row),
) -> Ended {
    for (at, row) in rows.iter().enumerate() {
        if stop() {
            return Ended::Cancelled;
        }
        if at >= budget {
            return Ended::BudgetSpent;
        }
        send(row);
    }
    Ended::Everything
}
