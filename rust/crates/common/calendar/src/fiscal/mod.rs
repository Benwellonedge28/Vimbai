//! Financial years.
//!
//! What a period is called and which days it has. Whether it is open or closed is decided by Accounting.

mod fiscal_calendar;
mod fiscal_definition;
mod fiscal_period;
mod fiscal_quarter;
mod fiscal_transition;
mod fiscal_year;
pub mod patterns;
mod resolution;

pub use fiscal_calendar::FiscalCalendar;
pub use fiscal_definition::Pattern;
pub use fiscal_period::FiscalPeriod;
pub use fiscal_transition::{DaysBetween, Transition};
pub use fiscal_year::{FiscalYear, Length};
