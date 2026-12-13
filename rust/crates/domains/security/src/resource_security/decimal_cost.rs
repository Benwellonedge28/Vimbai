//! Reject invalid or over-budget financial operands before parsing them.

use std::num::NonZeroUsize;

use vimbai_common::money::{measure_plain_decimal, PlainDecimalError};
use vimbai_store::{read::refused, StoreError};

pub(crate) fn require_operand(text: &str, digits: NonZeroUsize) -> Result<usize, StoreError> {
    measure_plain_decimal(text, digits).map_err(|error| match error {
        PlainDecimalError::Invalid => refused("protected amount must use plain decimal notation"),
        PlainDecimalError::DigitBudget => {
            refused("protected amount exceeds the decimal digit budget")
        }
    })
}
