//! Apply disclosure budgets with one extra row to detect a successor.

use std::num::NonZeroUsize;
use vimbai_store::{read::refused, StoreError};

#[derive(Clone, Copy)]
pub struct PageBudget(usize);

impl PageBudget {
    pub fn from_request(
        requested: Option<usize>,
        maximum: NonZeroUsize,
    ) -> Result<Self, StoreError> {
        let size = requested.unwrap_or(maximum.get());
        if size == 0 || size > maximum.get() {
            return Err(refused("ledger page size exceeds its configured budget"));
        }
        let budget = Self(size);
        budget.probe()?;
        Ok(budget)
    }

    pub fn size(self) -> usize {
        self.0
    }

    pub fn probe(self) -> Result<usize, StoreError> {
        self.0
            .checked_add(1)
            .filter(|value| i64::try_from(*value).is_ok())
            .ok_or_else(|| refused("ledger page size exceeds provider capacity"))
    }
}
