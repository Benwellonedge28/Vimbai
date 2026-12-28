//! Versions of a thing. Whether an older version still works with a newer one is for the owner of the thing.

mod comparison;
mod progression;
mod representation;

pub use comparison::compare_versions;
pub use progression::{activate, next_version, Active, Candidate};
pub use representation::{Version, VersionNumber};
