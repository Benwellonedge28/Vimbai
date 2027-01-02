//! A breach found while checking an entry: which invariant, and where, at the detail that may be shown. Breaches of a single line come
//! before breaches of the whole, so the first one reported is the one to fix first.

use crate::diagnostics::invariant_reference::invariant_of;
use crate::foundation::errors::LedgerError;
use crate::invariants::invariant_id::InvariantId;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Violation {
    pub invariant: Option<InvariantId>,
    /// The line, counted from 1, for a breach of one line.
    pub line: Option<usize>,
    pub error: LedgerError,
}

impl Violation {
    pub fn of(error: LedgerError) -> Self {
        let line = match &error {
            LedgerError::LineNotSingleSided { line }
            | LedgerError::NegativeAmount { line }
            | LedgerError::UnreadableCurrency { line }
            | LedgerError::TooManyPlaces { line } => Some(*line),
            _ => None,
        };
        Self {
            invariant: invariant_of(&error),
            line,
            error,
        }
    }
}

/// Line breaches first, in line order, then breaches of the whole.
pub fn in_order(mut found: Vec<Violation>) -> Vec<Violation> {
    found.sort_by_key(|one| (one.line.is_none(), one.line));
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_line_breach_is_reported_before_an_unbalanced_whole() {
        let found = in_order(vec![
            Violation::of(LedgerError::Unbalanced {
                currency: "USD".into(),
            }),
            Violation::of(LedgerError::NegativeAmount { line: 2 }),
            Violation::of(LedgerError::TooManyPlaces { line: 1 }),
        ]);
        assert_eq!(found[0].line, Some(1));
        assert_eq!(found[1].line, Some(2));
        assert_eq!(
            found[2].invariant.map(InvariantId::name).as_deref(),
            Some("LC-001")
        );
    }
}
