//! What a restore is for: recovering the same Book, inspecting a backup, reading a historical snapshot, or making an
//! independent copy. None of these makes anyone a writer.

use crate::foundation::identity::BookId;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Purpose {
    RecoverSameBook,
    Inspect,
    HistoricalSnapshot,
    IndependentCopy,
}

/// The Book a restore lands in: the same id when recovering it, a new one for an independent copy, none otherwise.
pub fn target(purpose: &Purpose, source: &BookId) -> Option<BookId> {
    match purpose {
        Purpose::RecoverSameBook => Some(source.clone()),
        Purpose::IndependentCopy => Some(BookId::fresh()),
        Purpose::Inspect | Purpose::HistoricalSnapshot => None,
    }
}

pub fn grants_writer(_purpose: &Purpose) -> bool {
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_copy_is_a_new_book_and_no_restore_makes_a_writer() {
        let source = BookId::parse("b").unwrap();
        assert_eq!(
            target(&Purpose::RecoverSameBook, &source),
            Some(source.clone())
        );
        assert_ne!(
            target(&Purpose::IndependentCopy, &source),
            Some(source.clone())
        );
        assert_eq!(target(&Purpose::Inspect, &source), None);
        assert!(!grants_writer(&Purpose::RecoverSameBook));
    }
}
