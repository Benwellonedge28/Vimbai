//! How exact a currency's money is. The arithmetic itself is Common's.

mod cash_increment;
mod minor_units;

pub(crate) use cash_increment::every_cash_increment;

pub use cash_increment::CashIncrement;
pub use minor_units::MinorUnits;
