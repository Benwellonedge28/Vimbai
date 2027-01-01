//! An effect: one committed entry, by its identity in its Book, with the movements it makes. Validated is not committed; an effect is made
//! only from an entry a store has confirmed.

use std::collections::BTreeMap;

use vimbai_common::Money;

use crate::foundation::errors::LedgerError;
use crate::invariants::identity::journal_identity::JournalIdentity;
use crate::model::entry::Entry;
use crate::model::movement::movements;
use crate::model::transaction_reference::TransactionRef;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Effect {
    pub identity: JournalIdentity,
    pub movements: BTreeMap<(String, String), Money>,
}

pub fn effect_of(entry: &Entry, confirmation: &TransactionRef) -> Result<Effect, LedgerError> {
    match confirmation.entry() {
        Some(id) if *id == entry.id => Ok(Effect {
            identity: JournalIdentity {
                book: entry.scope.book.clone(),
                entry: entry.id.clone(),
            },
            movements: movements(entry),
        }),
        _ => Err(LedgerError::UnknownOriginal {
            entry: entry.id.to_string(),
        }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::foundation::identifiers::{EntryId, OperationId};
    use crate::tests::{entry, line};

    #[test]
    fn an_effect_exists_only_for_an_entry_a_store_confirmed() {
        let one = entry(
            "b",
            "e1",
            vec![line("1", "cash", "5", "0"), line("2", "sales", "0", "5")],
        );
        let asked = TransactionRef::Requested(OperationId::new("op").unwrap());
        assert!(effect_of(&one, &asked).is_err());
        let confirmed = TransactionRef::Confirmed {
            operation: OperationId::new("op").unwrap(),
            entry: EntryId::new("e1").unwrap(),
            receipt: "r".into(),
        };
        assert_eq!(effect_of(&one, &confirmed).unwrap().movements.len(), 2);
    }
}
