//! A journal entry's identity: its Book and its id. Re-exported from the invariants so the journal and the checks share one type.

pub use crate::invariants::identity::journal_identity::JournalIdentity;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::foundation::identifiers::{BookId, EntryId};

    #[test]
    fn the_journals_identity_is_the_invariants_identity() {
        let one = JournalIdentity {
            book: BookId::new("b").unwrap(),
            entry: EntryId::new("e").unwrap(),
        };
        assert_eq!(one.clone(), one);
    }
}
