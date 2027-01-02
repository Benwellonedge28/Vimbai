//! How a stream ended: everything sent, the budget spent, or cancelled. An ended stream is not a posted entry.

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Ended {
    Everything,
    BudgetSpent,
    Cancelled,
}
