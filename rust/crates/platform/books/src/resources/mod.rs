//! Budgets for work on a Book: memory, processing and storage, with backpressure, cancellation and a plainly reported
//! degraded mode when a device cannot do everything. A transport's acknowledgement never proves the work was applied.

pub mod backpressure;
pub mod cancellation;
pub mod degradation;
pub mod hardware_capabilities;
pub mod memory_budget;
pub mod processing_budget;
pub mod storage_budget;
pub mod streaming;
pub mod validation;

use crate::errors::BookError;

/// A budget and what has been used of it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Budget {
    pub limit: u64,
    pub used: u64,
}

impl Budget {
    pub fn new(limit: u64) -> Self {
        Budget { limit, used: 0 }
    }

    /// Take `amount` from the budget, or refuse with what was asked and what is left.
    pub fn take(&mut self, amount: u64, what: &str) -> Result<(), BookError> {
        let after = self
            .used
            .checked_add(amount)
            .filter(|after| *after <= self.limit);
        match after {
            Some(after) => {
                self.used = after;
                Ok(())
            }
            None => Err(BookError::BudgetExceeded(format!(
                "{what} needs {amount}; {} is left.",
                self.limit - self.used
            ))),
        }
    }

    pub fn left(&self) -> u64 {
        self.limit - self.used
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_budget_refuses_past_its_limit() {
        let mut budget = Budget::new(10);
        budget.take(6, "ledger").unwrap();
        assert!(budget.take(5, "documents").is_err());
        assert_eq!(budget.left(), 4);
    }
}
