//! The kind of each refusal, so a caller can tell a wrong fact from a missing piece of evidence, a clash with something already held,
//! a format it cannot read, or work that ran out. The code of each error is stable whatever its wording.

use crate::foundation::errors::LedgerError;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ErrorKind {
    /// What was given is wrong.
    Invalid,
    /// It clashes with something already held.
    Conflict,
    /// Something needed was not given; no conclusion either way.
    Incomplete,
    /// A version or form this build does not know.
    Unsupported,
    /// The work allowed ran out; no conclusion either way.
    Exhausted,
}

impl ErrorKind {
    /// True when the refusal says nothing about whether the record is right: asking again with more evidence or more room may succeed.
    pub fn is_no_conclusion(self) -> bool {
        matches!(self, Self::Incomplete | Self::Exhausted)
    }
}

pub fn kind_of(error: &LedgerError) -> ErrorKind {
    use LedgerError as E;
    match error {
        E::Unreadable { .. }
        | E::TooFewLines
        | E::NoDay
        | E::LineNotSingleSided { .. }
        | E::NegativeAmount { .. }
        | E::UnreadableCurrency { .. }
        | E::TooManyPlaces { .. }
        | E::Unbalanced { .. }
        | E::ScopeMismatch { .. }
        | E::ReversalMismatch(_)
        | E::PartialReversalUnsupported
        | E::DuplicateKey { .. }
        | E::ChainBroken { .. }
        | E::BalanceDiscrepancy { .. }
        | E::SignatureNotOverThisCheckpoint => ErrorKind::Invalid,
        E::ConflictingRepeat { .. } | E::DuplicateEntry { .. } | E::AlreadyReversed { .. } => {
            ErrorKind::Conflict
        }
        E::UnknownOriginal { .. } | E::CoverageMismatch | E::IncomparableCut => {
            ErrorKind::Incomplete
        }
        E::UnsupportedVersion(_) => ErrorKind::Unsupported,
        E::BudgetExhausted => ErrorKind::Exhausted,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_wrong_fact_a_clash_missing_evidence_an_unknown_format_and_running_out_are_told_apart() {
        assert_eq!(kind_of(&LedgerError::TooFewLines), ErrorKind::Invalid);
        assert_eq!(
            kind_of(&LedgerError::AlreadyReversed { entry: "e".into() }),
            ErrorKind::Conflict
        );
        assert_eq!(
            kind_of(&LedgerError::UnknownOriginal { entry: "e".into() }),
            ErrorKind::Incomplete
        );
        assert_eq!(
            kind_of(&LedgerError::UnsupportedVersion("9".into())),
            ErrorKind::Unsupported
        );
        assert!(kind_of(&LedgerError::BudgetExhausted).is_no_conclusion());
        assert!(!kind_of(&LedgerError::TooFewLines).is_no_conclusion());
        // the code stays the same whatever the wording
        assert_eq!(
            LedgerError::Unbalanced {
                currency: "USD".into()
            }
            .code(),
            LedgerError::Unbalanced {
                currency: "EUR".into()
            }
            .code()
        );
    }
}
