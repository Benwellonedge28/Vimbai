//! Apply a policy evaluation budget before and after the scoped query.

use std::num::NonZeroUsize;

use vimbai_store::{read::refused, StoreError};

use crate::foundation::resource_budgets::PolicyBudget;
use super::exhaustion;

pub(crate) fn query_limit(budget: Option<NonZeroUsize>) -> Result<usize, StoreError> {
    match budget {
        None => Ok(1),
        Some(budget) => PolicyBudget(budget)
            .probe_limit()
            .ok_or_else(|| refused("policy simulation budget is out of range")),
    }
}

pub(crate) fn require_complete(
    budget: Option<NonZeroUsize>,
    results: usize,
) -> Result<(), StoreError> {
    if budget.is_some_and(|limit| !PolicyBudget(limit).allows(results)) {
        return Err(exhaustion::policy_budget_exhausted());
    }
    Ok(())
}
