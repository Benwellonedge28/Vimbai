//! What a calendar means to a business: weeks, months and financial years.
//!
//! Dates themselves are in `vimbai_common::temporal`. Nothing here reads a clock, and nothing here knows whether a period is open or closed.

#![forbid(unsafe_code)]

pub mod arithmetic;
pub mod civil;
mod error;
pub mod fiscal;

pub use error::CalendarError;

#[cfg(test)]
mod tests {
    use vimbai_common::temporal::{read_date, CivilDate};

    pub fn day(text: &str) -> CivilDate {
        read_date(text).expect("a date")
    }
}
