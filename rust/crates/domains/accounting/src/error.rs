//! The errors Accounting returns. Each is attached to the record it is about. A missing owner outcome, a conflict with the
//! original identity and a refusal before validation are different errors, and neither a timeout nor matching totals is
//! ever proof of posting. After a hand-off to the owner the answer is unresolved, with the original operation id; a later
//! lookup that finds an independent receipt qualifies it, and a changed request under the same id stays a conflict.

use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AccountingError {
    /// The source is not qualified, so nothing was prepared from it.
    UnqualifiedSource { record: String },
    /// The owner has not supplied a receipt for the operation.
    ReceiptMissing { operation: String },
    /// The request was handed to the owner and its outcome is not known yet.
    OutcomeUnknown { operation: String },
    /// The same operation id was used for a different request.
    Conflict { operation: String },
    /// The request was refused before validation, for example for scope.
    Refused { record: String, reason: String },
    /// The owner could not be reached; this is not a refusal.
    Unavailable { record: String },
    /// The work ran past its budget; the confirmed results so far stand.
    BudgetExceeded { processed: usize },
}

impl fmt::Display for AccountingError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnqualifiedSource { record } => {
                write!(formatter, "{record} is not a qualified source")
            }
            Self::ReceiptMissing { operation } => {
                write!(formatter, "there is no receipt for {operation}")
            }
            Self::OutcomeUnknown { operation } => {
                write!(formatter, "the outcome of {operation} is not known yet")
            }
            Self::Conflict { operation } => write!(
                formatter,
                "{operation} was already used for a different request"
            ),
            Self::Refused { record, reason } => write!(formatter, "{record} was refused: {reason}"),
            Self::Unavailable { record } => {
                write!(formatter, "the owner of {record} could not be reached")
            }
            Self::BudgetExceeded { processed } => {
                write!(formatter, "the work stopped after {processed} items")
            }
        }
    }
}

impl std::error::Error for AccountingError {}

/// What a lookup after a hand-off shows: the receipt if one exists, a conflict if the content changed, otherwise still
/// unknown.
pub fn after_handoff(
    operation: &str,
    sent_digest: &str,
    held_digest: Option<&str>,
    receipt: Option<&str>,
) -> Result<String, AccountingError> {
    match (held_digest, receipt) {
        (Some(held), _) if held != sent_digest => Err(AccountingError::Conflict {
            operation: operation.into(),
        }),
        (_, Some(receipt)) => Ok(receipt.into()),
        _ => Err(AccountingError::OutcomeUnknown {
            operation: operation.into(),
        }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_handoff_is_unresolved_until_a_receipt_is_found() {
        assert_eq!(
            after_handoff("op-1", "d1", Some("d1"), None),
            Err(AccountingError::OutcomeUnknown {
                operation: "op-1".into()
            })
        );
        assert_eq!(
            after_handoff("op-1", "d1", Some("d1"), Some("J-9")).unwrap(),
            "J-9"
        );
        assert_eq!(
            after_handoff("op-1", "d2", Some("d1"), Some("J-9")),
            Err(AccountingError::Conflict {
                operation: "op-1".into()
            })
        );
    }

    #[test]
    fn unavailable_is_not_refused() {
        assert_ne!(
            AccountingError::Unavailable { record: "r".into() },
            AccountingError::Refused {
                record: "r".into(),
                reason: "scope".into()
            }
        );
        assert!(AccountingError::Unavailable { record: "r".into() }
            .to_string()
            .contains("could not be reached"));
    }
}
