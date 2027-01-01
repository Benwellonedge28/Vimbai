//! A service's result: the value, the coverage it was read with, the grade the service can give it, and where it came from, kept
//! side by side. A proof is never derived from a value, and a zero read over part of a Book is not the zero of the whole.

use crate::foundation::completeness::Completeness;
use crate::foundation::provenance::Provenance;
use crate::foundation::scope::ServiceScope;

/// What the service can say of a value.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Grade {
    /// Nothing is known of how it was read.
    Unknown,
    /// Read, but over only part of what was asked.
    Partial,
    /// Read over everything asked, at one cut.
    Complete,
    /// Complete, and checked by the ledger kernel.
    Verified,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Observed<T> {
    pub value: T,
    pub grade: Grade,
    pub provenance: Provenance,
    pub scope: ServiceScope,
    /// A reference to the evidence a kernel check gave, when there is one.
    pub proof: Option<String>,
}

impl<T> Observed<T> {
    pub fn complete(value: T, provenance: Provenance, scope: ServiceScope) -> Self {
        Self {
            value,
            grade: Grade::Complete,
            provenance,
            scope,
            proof: None,
        }
    }

    pub fn with_coverage(
        value: T,
        coverage: &Completeness,
        provenance: Provenance,
        scope: ServiceScope,
    ) -> Self {
        let grade = match coverage {
            Completeness::Complete => Grade::Complete,
            Completeness::Partial => Grade::Partial,
            Completeness::Unknown => Grade::Unknown,
        };
        Self {
            value,
            grade,
            provenance,
            scope,
            proof: None,
        }
    }

    /// Verified, by the kernel's evidence. Only a complete result can be.
    pub fn verified(mut self, proof: &str) -> Self {
        if self.grade == Grade::Complete {
            self.grade = Grade::Verified;
            self.proof = Some(proof.to_owned());
        }
        self
    }

    pub fn map<U>(self, change: impl FnOnce(T) -> U) -> Observed<U> {
        Observed {
            value: change(self.value),
            grade: self.grade,
            provenance: self.provenance,
            scope: self.scope,
            proof: self.proof,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use vimbai_common::Money;

    #[test]
    fn a_zero_read_completely_and_a_zero_read_in_part_keep_their_grades() {
        let scope = ServiceScope::book("t", "b").unwrap();
        let provenance = Provenance::read("journal", 1, "2027-01-01");
        let whole = Observed::with_coverage(
            Money::zero(),
            &Completeness::Complete,
            provenance.clone(),
            scope.clone(),
        );
        let part =
            Observed::with_coverage(Money::zero(), &Completeness::Partial, provenance, scope);
        assert_eq!(whole.value, part.value);
        assert_ne!(whole.grade, part.grade);
        assert_eq!(
            part.verified("proof-1").grade,
            Grade::Partial,
            "a partial read is never verified"
        );
        assert_eq!(whole.verified("proof-1").proof.as_deref(), Some("proof-1"));
    }
}
