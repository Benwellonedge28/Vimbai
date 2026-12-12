//! Require a decimal to fit the ledger's exact wire scale.

use std::num::NonZeroUsize;

use vimbai_store::{amounts::WIRE_AMOUNT_SCALE, read::refused, StoreError};

use crate::resource_security::decimal_cost;

pub(super) fn require_wire_operand(
    text: &str,
    digit_budget: NonZeroUsize,
) -> Result<(), StoreError> {
    let exact_scale = decimal_cost::require_operand(text, digit_budget)?;
    if exact_scale
        > usize::try_from(WIRE_AMOUNT_SCALE).map_err(|_| refused("invalid journal wire scale"))?
    {
        return Err(refused(
            "protected amount cannot be stored at the journal wire scale without rounding",
        ));
    }
    Ok(())
}
