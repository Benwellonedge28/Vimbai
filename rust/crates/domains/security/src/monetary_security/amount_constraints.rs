//! Reject a derived journal total that cannot describe a debit movement.

use vimbai_common::Money;
use vimbai_store::{read::refused, StoreError};

pub(super) fn require_positive_total(total: &Money) -> Result<(), StoreError> {
    if total.is_zero() || total.is_negative() {
        return Err(refused(
            "protected journal requires a positive exact debit total",
        ));
    }
    Ok(())
}
