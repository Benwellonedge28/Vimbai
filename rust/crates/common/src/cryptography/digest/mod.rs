//! A digest shows whether bytes changed. It does not show who made them, or that anybody was allowed to.

mod algorithm;
mod representation;
mod validation;

pub use algorithm::DigestAlgorithm;
pub use representation::Digest;
pub use validation::read_digest;
