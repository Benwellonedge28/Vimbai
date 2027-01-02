//! Where a posting request stands: prepared, validated, committed with a store's receipt, refused, or unknown because the answer was
//! lost. Only a receipt makes it committed.

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Stage {
    Prepared,
    Validated,
    Committed { receipt: String },
    Refused { code: &'static str },
    Unknown,
}

impl Stage {
    pub fn receipt(&self) -> Option<&str> {
        match self {
            Self::Committed { receipt } => Some(receipt),
            _ => None,
        }
    }

    /// Allowed next stages. A lost answer is settled only by reading, into committed or refused.
    pub fn may_become(&self, next: &Self) -> bool {
        matches!(
            (self, next),
            (Self::Prepared, Self::Validated | Self::Refused { .. })
                | (
                    Self::Validated,
                    Self::Committed { .. } | Self::Refused { .. } | Self::Unknown
                )
                | (Self::Unknown, Self::Committed { .. } | Self::Refused { .. })
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_committed_request_has_a_receipt_and_nothing_leaves_committed() {
        let committed = Stage::Committed {
            receipt: "r-1".into(),
        };
        assert_eq!(committed.receipt(), Some("r-1"));
        assert_eq!(Stage::Validated.receipt(), None);
        assert!(Stage::Validated.may_become(&Stage::Unknown));
        assert!(Stage::Unknown.may_become(&committed));
        assert!(!committed.may_become(&Stage::Refused { code: "x" }));
        assert!(!Stage::Prepared.may_become(&committed));
    }
}
