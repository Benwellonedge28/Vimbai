//! A read-only view of a snapshot. It can be looked at; nothing in it can be changed or copied into another Book by
//! viewing it.

use super::creation::Snapshot;
use crate::errors::BookError;
use crate::foundation::identity::BookId;

pub struct View<'a> {
    snapshot: &'a Snapshot,
}

impl<'a> View<'a> {
    pub fn of(snapshot: &'a Snapshot) -> Self {
        View { snapshot }
    }

    pub fn part(&self, name: &str) -> Option<&[u8]> {
        self.snapshot.bytes.get(name).map(Vec::as_slice)
    }

    /// Whether this view may feed another Book. Only its own.
    pub fn may_feed(&self, book: &BookId) -> Result<(), BookError> {
        if &self.snapshot.descriptor.book == book {
            Ok(())
        } else {
            Err(BookError::Unauthorized(
                "A snapshot belongs to its own Book; another Book cannot take its data.".into(),
            ))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::foundation::book_type::Classification;
    use crate::snapshots::creation::take;

    #[test]
    fn a_new_company_cannot_take_a_predecessors_data() {
        let book = BookId::parse("old").unwrap();
        let snapshot = take(
            &book,
            &Classification::Unresolved { legacy_tier: None },
            1,
            "t",
            [("ledger".into(), b"l".to_vec())].into(),
            vec![],
        );
        let view = View::of(&snapshot);
        assert_eq!(view.part("ledger"), Some(&b"l"[..]));
        assert!(view.may_feed(&book).is_ok());
        assert!(view.may_feed(&BookId::parse("new").unwrap()).is_err());
    }
}
