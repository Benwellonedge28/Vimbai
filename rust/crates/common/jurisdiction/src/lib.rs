#![forbid(unsafe_code)]
//! Which places there are, what they were called and when, what holds what, and which of them apply on a day.
//!
//! It holds references, not conclusions. It says which places a Book names and which places hold them; whether a tax or a law
//! applies there is for the part that owns that rule. When two places could be meant, both are returned and none is chosen.
//! Nothing here reads a clock, a file or the network.

mod error;

pub mod authorities;
pub mod context;
pub mod countries;
pub mod custom;
pub mod definition;
pub mod historical;
pub mod identity;
pub mod provenance;
pub mod recognition;
pub mod registry;
pub mod relationships;
pub mod resolution;
pub mod standards;
pub mod temporal;

pub use error::JurisdictionError;

#[cfg(test)]
mod tests {
    use vimbai_common::temporal::{read_date, CivilDate};

    pub fn day(text: &str) -> CivilDate {
        read_date(text).expect("a date")
    }
}
