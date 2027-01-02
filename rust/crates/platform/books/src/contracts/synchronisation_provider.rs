//! What Books hands the sync owner: the Book's descriptor at a version and a qualified cut point. Books does not carry
//! sync messages or replicate anything itself, and a restored Book's history is not current authority to sync.

use super::Outcome;
use crate::foundation::identity::BookId;

/// The cut Books offers: which Book, which descriptor revision, up to which sequence.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Cut {
    pub book: BookId,
    pub descriptor_revision: u32,
    pub through_sequence: i64,
}

pub trait SynchronisationProvider {
    fn accept(&self, cut: &Cut) -> Outcome<()>;
}

/// The cut to hand over, only for a Book that may sync now: not a restored Book still waiting for current checks.
pub fn cut_for(
    book: &BookId,
    descriptor_revision: u32,
    through_sequence: i64,
    restored_pending_checks: bool,
) -> Option<Cut> {
    (!restored_pending_checks).then(|| Cut {
        book: book.clone(),
        descriptor_revision,
        through_sequence,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn restored_history_is_not_handed_to_sync() {
        let book = BookId::parse("b").unwrap();
        assert!(cut_for(&book, 2, 40, true).is_none());
        assert_eq!(cut_for(&book, 2, 40, false).unwrap().through_sequence, 40);
    }
}
