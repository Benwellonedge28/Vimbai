//! Which catalogued invariant each refusal upholds, so a diagnostic can cite the rule rather than restate it.

use crate::foundation::errors::LedgerError;
use crate::invariants::invariant_id::InvariantId;

/// The invariant a refusal upholds, when it upholds one.
pub fn invariant_of(error: &LedgerError) -> Option<InvariantId> {
    use LedgerError as E;
    let number = match error {
        E::Unbalanced { .. } => 1,
        E::TooManyPlaces { .. } => 3,
        E::NegativeAmount { .. } => 5,
        E::LineNotSingleSided { .. } => 6,
        E::TooFewLines => 7,
        E::ScopeMismatch { .. } => 10,
        E::ReversalMismatch(_) | E::PartialReversalUnsupported | E::AlreadyReversed { .. } => 14,
        E::UnreadableCurrency { .. } => 16,
        E::BudgetExhausted => 20,
        E::ConflictingRepeat { .. } => 22,
        E::ChainBroken { .. } => 25,
        E::SignatureNotOverThisCheckpoint => 28,
        E::CoverageMismatch | E::IncomparableCut => 29,
        E::UnsupportedVersion(_) => 27,
        _ => return None,
    };
    InvariantId::new(number).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_refusal_cites_the_catalogued_rule_it_upholds() {
        let cite = |error| invariant_of(&error).map(InvariantId::name);
        assert_eq!(
            cite(LedgerError::Unbalanced {
                currency: "USD".into()
            })
            .as_deref(),
            Some("LC-001")
        );
        assert_eq!(
            cite(LedgerError::PartialReversalUnsupported).as_deref(),
            Some("LC-014")
        );
        assert_eq!(
            cite(LedgerError::SignatureNotOverThisCheckpoint).as_deref(),
            Some("LC-028")
        );
        assert_eq!(cite(LedgerError::NoDay), None);
    }
}
