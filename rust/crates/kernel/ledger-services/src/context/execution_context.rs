//! The budget and the cancel signal a read runs under. They decide how much is read before the read stops and says so; they never
//! change what a figure is.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

#[derive(Clone, Debug, Default)]
pub struct ExecutionContext {
    pub operation: String,
    /// The most records this read may look at before it stops and says it stopped.
    pub budget: Option<u64>,
    pub label: String,
    cancelled: Arc<AtomicBool>,
}

impl PartialEq for ExecutionContext {
    fn eq(&self, other: &Self) -> bool {
        self.operation == other.operation
            && self.budget == other.budget
            && self.label == other.label
    }
}

impl ExecutionContext {
    pub fn new(operation: &str, budget: Option<u64>, label: &str) -> Self {
        Self {
            operation: operation.to_owned(),
            budget,
            label: label.to_owned(),
            ..Self::default()
        }
    }

    pub fn cancel(&self) {
        self.cancelled.store(true, Ordering::SeqCst);
    }

    pub fn cancelled(&self) -> bool {
        self.cancelled.load(Ordering::SeqCst)
    }

    /// Whether a read that has looked at `seen` records may look at one more.
    pub fn may_continue(&self, seen: u64) -> bool {
        !self.cancelled() && self.budget.is_none_or(|most| seen < most)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn two_budgets_for_one_operation_stay_two_and_cancel_stops_a_read() {
        let small = ExecutionContext::new("op", Some(1), "small");
        let large = ExecutionContext::new("op", Some(100), "large");
        assert_ne!(small, large);
        assert!(!small.may_continue(1) && large.may_continue(1));
        large.cancel();
        assert!(!large.may_continue(0));
    }
}
