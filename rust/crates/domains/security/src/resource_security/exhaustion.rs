//! Preserve the established response when simulation exhausts its budget.

use vimbai_store::{read::refused, StoreError};

pub(super) fn policy_budget_exhausted() -> StoreError {
    refused("policy simulation budget exhausted")
}
