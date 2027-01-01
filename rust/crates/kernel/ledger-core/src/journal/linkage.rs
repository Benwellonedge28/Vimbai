//! Links between entries, by kind: this entry reverses, adjusts or restates that one. A link never crosses into another Book.

use crate::corrections::correction_reference::Relation;
use crate::foundation::errors::LedgerError;
use crate::invariants::identity::journal_identity::JournalIdentity;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Link {
    pub from: JournalIdentity,
    pub to: JournalIdentity,
    pub relation: Relation,
}

pub fn link(
    from: JournalIdentity,
    to: JournalIdentity,
    relation: Relation,
) -> Result<Link, LedgerError> {
    if from.book != to.book {
        return Err(LedgerError::ScopeMismatch {
            expected: from.book.to_string(),
            found: to.book.to_string(),
        });
    }
    if from.entry == to.entry {
        return Err(LedgerError::UnknownOriginal {
            entry: to.entry.to_string(),
        });
    }
    Ok(Link { from, to, relation })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::foundation::identifiers::{BookId, EntryId};

    fn at(book: &str, entry: &str) -> JournalIdentity {
        JournalIdentity {
            book: BookId::new(book).unwrap(),
            entry: EntryId::new(entry).unwrap(),
        }
    }

    #[test]
    fn a_link_stays_in_its_book_and_never_points_at_itself() {
        assert!(link(at("b", "e2"), at("b", "e1"), Relation::Reverses).is_ok());
        assert!(link(at("b", "e2"), at("c", "e1"), Relation::Reverses).is_err());
        assert!(link(at("b", "e1"), at("b", "e1"), Relation::Adjusts).is_err());
    }
}
