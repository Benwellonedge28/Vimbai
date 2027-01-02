//! Before an entry is written it is known by the operation that asked for it; after a store confirms it, by the entry it became. The two
//! are different facts and one is never taken for the other.

use crate::foundation::identifiers::{EntryId, OperationId};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TransactionRef {
    Requested(OperationId),
    Confirmed {
        operation: OperationId,
        entry: EntryId,
        receipt: String,
    },
}

impl TransactionRef {
    pub fn entry(&self) -> Option<&EntryId> {
        match self {
            Self::Requested(_) => None,
            Self::Confirmed { entry, .. } => Some(entry),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_request_has_no_entry_until_a_store_confirms_one() {
        let asked = TransactionRef::Requested(OperationId::new("op-1").unwrap());
        assert_eq!(asked.entry(), None);
        let done = TransactionRef::Confirmed {
            operation: OperationId::new("op-1").unwrap(),
            entry: EntryId::new("e-1").unwrap(),
            receipt: "r-1".into(),
        };
        assert_eq!(done.entry().map(EntryId::as_str), Some("e-1"));
    }
}
