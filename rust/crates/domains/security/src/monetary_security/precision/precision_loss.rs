//! Verify that a derived amount can be represented without precision loss.

use vimbai_common::Money;
use vimbai_store::{amounts::WIRE_AMOUNT_SCALE, read::refused, StoreError};

pub(crate) fn require_exact_wire_value(value: &Money) -> Result<(), StoreError> {
    if value.round(WIRE_AMOUNT_SCALE) != *value {
        return Err(refused(
            "derived protected amount cannot be represented without rounding",
        ));
    }
    Ok(())
}
