//! Checks on an amount before it is used. Whether an amount is allowed in the accounts is for the ledger.

mod amount;
mod currency_compatibility;
mod scale;

pub use amount::{admit_amount, AmountRule};
pub use currency_compatibility::same_currency;
pub use scale::{fits_places, written_places};
