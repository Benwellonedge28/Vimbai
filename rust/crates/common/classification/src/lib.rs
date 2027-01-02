#![forbid(unsafe_code)]
//! Schemes of categories: their codes, what each means, which is broader than which, and what is assigned to them on a day.
//!
//! A category describes; it never decides how something is booked. Whether a cost is an asset or an expense is Accounting's
//! decision. A code is text and keeps its zeros, and the same code in two schemes or two editions is two references. Nothing here
//! reads a clock, a file or the network.

mod error;

pub mod aggregation;
pub mod assignments;
pub mod classification;
pub mod codes;
pub mod concepts;
pub mod crosswalks;
pub mod identity;
pub mod mappings;
pub mod registry;
pub mod relationships;
pub mod schemes;
pub mod traversal;

pub use error::ClassificationError;

#[cfg(test)]
mod tests {
    use vimbai_common::temporal::{read_date, CivilDate};

    pub fn day(text: &str) -> CivilDate {
        read_date(text).expect("a date")
    }
}
