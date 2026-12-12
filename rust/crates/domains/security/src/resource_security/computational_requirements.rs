//! Reject excessive cross-account report work before invoking accounting calculations.

use std::num::NonZeroUsize;

use vimbai_store::StoreError;

pub(crate) fn require_report_work(
    accounts: usize,
    journal_records: usize,
    allowance: NonZeroUsize,
) -> Result<(), StoreError> {
    let work = accounts.max(1).checked_mul(journal_records.max(1));
    if work.is_some_and(|work| work <= allowance.get()) {
        Ok(())
    } else {
        Err(StoreError::Conflict(
            "report calculation exceeds the configured work budget".into(),
        ))
    }
}
