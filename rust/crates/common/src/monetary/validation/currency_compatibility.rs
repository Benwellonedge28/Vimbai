//! Whether two amounts are in one currency.

use crate::errors::ConversionError;
use crate::monetary::representation::CurrencyAmount;

/// Letter for letter. An old and a new edition of a currency have different ids, and so are different.
pub fn same_currency(a: &CurrencyAmount, b: &CurrencyAmount) -> Result<(), ConversionError> {
    if a.currency() == b.currency() {
        Ok(())
    } else {
        Err(ConversionError::UnitMismatch)
    }
}
