#![forbid(unsafe_code)]
//! Standards by reference: who issued each, its editions, when each was published, adopted and applies, and what may be shown of it.
//!
//! Published, adopted and applicable are three facts, and none follows from another. A standard's text is copyright, so only references
//! are held. Whether a set of books complies is not decided here: Compliance and Accounting decide it. Nothing reads a clock, a file
//! or the network.

mod error;

pub mod adoption;
pub mod authorities;
pub mod capabilities;
pub mod definitions;
pub mod editions;
pub mod identity;
pub mod licensing;
pub mod registry;

pub use error::StandardsError;

#[cfg(test)]
pub(crate) mod tests {
    use vimbai_common::temporal::{read_date, CivilDate};

    pub fn day(text: &str) -> CivilDate {
        read_date(text).expect("a date")
    }
}
