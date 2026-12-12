//! Stable, redacted errors for journal monetary resource admission.

use vimbai_store::{read::refused, StoreError};

pub(super) fn line_budget() -> StoreError {
    refused("security.journal.amount_line_budget_exhausted")
}

pub(super) fn work_budget() -> StoreError {
    refused("security.journal.amount_work_budget_exhausted")
}

pub(super) fn memory_budget() -> StoreError {
    refused("security.journal.amount_input_budget_exhausted")
}
