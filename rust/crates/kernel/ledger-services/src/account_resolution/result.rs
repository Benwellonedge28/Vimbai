//! What a resolution answers. Each is its own case, and none is turned into another: an ambiguity is not the first candidate, a
//! missing account is not an unresolved one, and an inactive account is not replaced.

use crate::account_resolution::candidates::Candidate;
use crate::account_resolution::eligibility::Ineligible;
use crate::account_resolution::resolution_evidence::ResolutionEvidence;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Resolution {
    /// One account, by role or as named, checked for the day and kind.
    Qualified {
        number: String,
        evidence: ResolutionEvidence,
    },
    /// One account found by name in a roleless chart, through the compatibility path.
    Compatibility {
        number: String,
        evidence: ResolutionEvidence,
    },
    Ambiguous(Vec<Candidate>),
    /// The whole chart holds nothing for this.
    Missing(String),
    /// Nothing was found in the part of the chart that was read.
    Unresolved(String),
    /// The account asked for cannot take the posting.
    Ineligible {
        number: String,
        why: Ineligible,
    },
    /// The chart could not be read.
    Unavailable(String),
}

impl Resolution {
    /// The account number, only when there is exactly one account to post to.
    pub fn account(&self) -> Option<&str> {
        match self {
            Self::Qualified { number, .. } | Self::Compatibility { number, .. } => Some(number),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_one_account_answers_with_a_number() {
        assert_eq!(Resolution::Missing("sales".into()).account(), None);
        assert_eq!(Resolution::Ambiguous(Vec::new()).account(), None);
        let evidence = ResolutionEvidence {
            account: "4000".into(),
            record_edition: String::new(),
            purpose: "sales".into(),
            chart_edition: 1,
            reason: "role".into(),
        };
        assert_eq!(
            Resolution::Qualified {
                number: "4000".into(),
                evidence
            }
            .account(),
            Some("4000")
        );
    }
}
