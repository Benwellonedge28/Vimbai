//! What part of a year lies between two days, as contracts count it.

mod actual_actual_afb;
mod actual_actual_icma;
mod actual_actual_isda;
mod business_252;
mod convention;
mod thirty_360_us;
mod year_fraction;

pub use business_252::business_252;
pub use convention::DayCount;
pub use year_fraction::YearFraction;
