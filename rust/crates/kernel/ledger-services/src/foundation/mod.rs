//! The words every ledger service shares: whose scope a read is for, which edition of which source it read, how much of what it
//! was asked it covered, and what it is sure of. Money, dates and the kernel's own identities are reused, never made again here.
//!
//! A value on its own proves nothing. Two results that print the same figure can come from different editions of their source, or
//! cover different parts of what was asked, so every result a service gives carries its provenance and its coverage beside it.

pub mod capabilities;
pub mod completeness;
pub mod consistency;
pub mod contracts;
pub mod errors;
pub mod identifiers;
pub mod provenance;
pub mod references;
pub mod results;
pub mod scope;
pub mod types;
pub mod versions;

pub use completeness::CoverageReport;
pub use errors::ServiceError;
pub use provenance::Provenance;
pub use results::{Grade, Observed};
pub use scope::ServiceScope;

#[cfg(test)]
mod tests {
    use super::*;
    use vimbai_common::Money;

    #[test]
    fn two_results_of_the_same_amount_from_different_editions_are_kept_apart() {
        let scope = ServiceScope::book("tenant-1", "book-1").expect("a scope");
        let amount = Money::parse("10").unwrap();
        let first = Observed::complete(
            amount.clone(),
            Provenance::read("journal", 1, "2027-01-01"),
            scope.clone(),
        );
        let second =
            Observed::complete(amount, Provenance::read("journal", 2, "2027-01-01"), scope);
        assert_eq!(first.value, second.value);
        assert_ne!(
            first, second,
            "the same figure from two editions is two results"
        );
        assert_ne!(first.provenance.edition, second.provenance.edition);
    }
}
