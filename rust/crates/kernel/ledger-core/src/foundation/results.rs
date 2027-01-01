//! A result as the kernel gives it: whether the input was accepted, kept apart from whether it was durably written. The kernel can
//! only assess; a store's receipt says whether anything was written, and until one is given that is unknown, not assumed.

use crate::foundation::errors::LedgerError;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Assessment {
    Accepted,
    Refused(LedgerError),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Durability {
    /// No store has said anything yet.
    Unknown,
    /// A store's receipt, by its own reference.
    Written { receipt: String },
    /// A store said it wrote nothing.
    NotWritten,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ResultEnvelope {
    pub assessment: Assessment,
    pub durability: Durability,
}

impl ResultEnvelope {
    /// What the kernel alone can say: its assessment, with durability unknown.
    pub fn assessed(assessment: Assessment) -> Self {
        Self {
            assessment,
            durability: Durability::Unknown,
        }
    }

    /// A store's answer added. A refused input has nothing to write, so a receipt for it is refused.
    pub fn with_store_answer(self, durability: Durability) -> Result<Self, LedgerError> {
        if matches!(self.assessment, Assessment::Refused(_))
            && matches!(durability, Durability::Written { .. })
        {
            return Err(LedgerError::Unreadable {
                what: "a receipt for a refused entry",
                said: String::new(),
            });
        }
        Ok(Self { durability, ..self })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_accepted_entry_without_a_receipt_is_accepted_and_not_known_to_be_written() {
        let kernel = ResultEnvelope::assessed(Assessment::Accepted);
        assert_eq!(kernel.assessment, Assessment::Accepted);
        assert_eq!(kernel.durability, Durability::Unknown);
        let stored = kernel
            .with_store_answer(Durability::Written {
                receipt: "r-1".into(),
            })
            .unwrap();
        assert!(matches!(stored.durability, Durability::Written { .. }));
        let refused = ResultEnvelope::assessed(Assessment::Refused(LedgerError::TooFewLines));
        assert!(refused
            .with_store_answer(Durability::Written {
                receipt: "r-2".into()
            })
            .is_err());
    }
}
