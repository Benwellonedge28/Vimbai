//! The context a validation runs in: the Book it is for and whether the entry is a draft or a posting. A posting is held to every rule; a
//! draft may leave some facts unresolved.

use crate::foundation::scope::LedgerScope;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stage {
    Draft,
    Posting,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Context {
    pub book: LedgerScope,
    pub stage: Stage,
}

impl Context {
    pub fn requires_everything(&self) -> bool {
        self.stage == Stage::Posting
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::foundation::identifiers::BookId;

    #[test]
    fn only_a_posting_is_held_to_every_rule() {
        let book = LedgerScope::book(BookId::new("b").unwrap());
        assert!(Context {
            book: book.clone(),
            stage: Stage::Posting
        }
        .requires_everything());
        assert!(!Context {
            book,
            stage: Stage::Draft
        }
        .requires_everything());
    }
}
