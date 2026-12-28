//! What a calendar means to a business: weeks, months, financial years, holidays and working days.
//!
//! Dates themselves are in `vimbai_common::temporal`. Nothing here reads a clock, and nothing here knows whether a period is open or closed.

#![forbid(unsafe_code)]

pub mod arithmetic;
pub mod business_days;
pub mod civil;
pub mod conventions;
mod error;
pub mod fiscal;
pub mod holidays;
pub mod intervals;
pub mod localisation;
pub mod recurrence;
pub mod schedules;
pub mod systems;
pub mod timezones;

pub use error::CalendarError;

#[cfg(test)]
mod tests {
    use vimbai_common::temporal::{read_date, CivilDate};

    pub fn day(text: &str) -> CivilDate {
        read_date(text).expect("a date")
    }
}
