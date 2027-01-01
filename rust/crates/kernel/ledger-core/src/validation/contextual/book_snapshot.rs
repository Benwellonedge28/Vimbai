//! The Book a validation ran against, at an exact edition. A Book is named by its id; its display name never stands for it.

use crate::foundation::errors::LedgerError;
use crate::foundation::scope::LedgerScope;
use crate::foundation::versions::StateEdition;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BookSnapshot {
    pub scope: LedgerScope,
    pub edition: Option<StateEdition>,
    pub shown_as: String,
}

impl BookSnapshot {
    pub fn edition(&self) -> Result<StateEdition, LedgerError> {
        self.edition.ok_or(LedgerError::Unreadable {
            what: "the Book's edition",
            said: self.shown_as.clone(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::scope;

    #[test]
    fn a_book_snapshot_without_its_edition_does_not_count() {
        assert!(BookSnapshot {
            scope: scope("b"),
            edition: None,
            shown_as: "Shop".into()
        }
        .edition()
        .is_err());
        assert_eq!(
            BookSnapshot {
                scope: scope("b"),
                edition: Some(StateEdition(3)),
                shown_as: "Shop".into()
            }
            .edition(),
            Ok(StateEdition(3))
        );
    }
}
