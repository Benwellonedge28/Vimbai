//! What may leave the kernel in a report, a log or a metric: the code, the kind, the invariant and the position, never the text a
//! caller sent or an amount. A field held back says it was withheld; it is never shown as empty.

use crate::diagnostics::error_codes::{kind_of, ErrorKind};
use crate::diagnostics::invariant_reference::invariant_of;
use crate::foundation::errors::LedgerError;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Field {
    Shown(String),
    Withheld,
}

/// A refusal as it may be reported outside the kernel.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SafeDiagnostic {
    pub code: &'static str,
    pub kind: ErrorKind,
    pub invariant: Option<String>,
    /// Where: a line, a position or a currency code. Never an amount.
    pub at: Field,
    /// What the caller sent, always withheld.
    pub given: Field,
}

pub fn redact(error: &LedgerError) -> SafeDiagnostic {
    use LedgerError as E;
    let at = match error {
        E::LineNotSingleSided { line }
        | E::NegativeAmount { line }
        | E::UnreadableCurrency { line }
        | E::TooManyPlaces { line } => Field::Shown(format!("line {line}")),
        E::Unbalanced { currency } => Field::Shown(currency.clone()),
        E::ChainBroken { sequence, .. } => Field::Shown(format!("position {sequence}")),
        _ => Field::Withheld,
    };
    let given = Field::Withheld;
    SafeDiagnostic {
        code: error.code(),
        kind: kind_of(error),
        invariant: invariant_of(error).map(|one| one.name()),
        at,
        given,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_report_carries_the_code_and_the_place_and_never_what_was_sent() {
        let said = LedgerError::Unreadable {
            what: "an amount",
            said: "1234.56 to account 4000".into(),
        };
        let safe = redact(&said);
        assert_eq!(safe.given, Field::Withheld);
        assert_eq!(safe.at, Field::Withheld);
        assert!(!format!("{safe:?}").contains("1234"));
        let line = redact(&LedgerError::TooManyPlaces { line: 2 });
        assert_eq!(line.at, Field::Shown("line 2".into()));
        assert_eq!(line.invariant.as_deref(), Some("LC-003"));
        assert_ne!(Field::Withheld, Field::Shown(String::new()));
    }
}
