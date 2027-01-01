//! How much of what was asked a read covered, named by what is missing and what was not expected, never by a count alone: two lists
//! of the same length can still disagree about every member.

use std::collections::BTreeSet;

use vimbai_ledger_core::foundation::contracts::Coverage;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Completeness {
    /// Every expected member was observed, and nothing else.
    Complete,
    /// Some were observed; the rest are named.
    Partial,
    /// Nothing can be said, because what was expected is not known.
    Unknown,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CoverageReport {
    pub completeness: Completeness,
    pub missing: Vec<String>,
    pub unexpected: Vec<String>,
}

impl CoverageReport {
    /// Compare what was expected with what was observed, by member.
    pub fn compare(expected: Option<&[&str]>, observed: &[&str]) -> Self {
        let Some(expected) = expected else {
            return Self {
                completeness: Completeness::Unknown,
                missing: Vec::new(),
                unexpected: Vec::new(),
            };
        };
        let wanted: BTreeSet<&str> = expected.iter().copied().collect();
        let seen: BTreeSet<&str> = observed.iter().copied().collect();
        let missing: Vec<String> = wanted
            .difference(&seen)
            .map(|one| (*one).to_owned())
            .collect();
        let unexpected: Vec<String> = seen
            .difference(&wanted)
            .map(|one| (*one).to_owned())
            .collect();
        let completeness = if missing.is_empty() && unexpected.is_empty() {
            Completeness::Complete
        } else {
            Completeness::Partial
        };
        Self {
            completeness,
            missing,
            unexpected,
        }
    }

    /// The kernel's coverage from a count of records checked, for a check that counted rather than named.
    pub fn counted(checked: u64, of: u64) -> Coverage {
        Coverage::of(checked, of)
    }

    pub fn is_complete(&self) -> bool {
        self.completeness == Completeness::Complete
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn two_lists_of_two_name_the_missing_and_the_unexpected() {
        let report = CoverageReport::compare(Some(&["A", "B"]), &["A", "C"]);
        assert_eq!(report.completeness, Completeness::Partial);
        assert_eq!(report.missing, vec!["B"]);
        assert_eq!(report.unexpected, vec!["C"]);
        assert_eq!(
            CoverageReport::compare(None, &["A"]).completeness,
            Completeness::Unknown
        );
        assert!(!CoverageReport::counted(1, 2).is_complete());
    }
}
