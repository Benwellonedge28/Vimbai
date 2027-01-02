//! A reference to a Book for a protected operation: its tenant, its id and the descriptor revision the caller read. A
//! display label is never a reference.

use super::identity::BookId;
use crate::errors::BookError;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BookReference {
    /// The organisation the Book belongs to, or none.
    pub tenant: Option<String>,
    pub book: BookId,
    pub descriptor_revision: u32,
}

impl BookReference {
    /// Refuse a protected operation whose reference names another tenant, another Book or an older descriptor.
    pub fn require_current(
        &self,
        tenant: Option<&str>,
        book: &BookId,
        revision: u32,
    ) -> Result<(), BookError> {
        if self.tenant.as_deref() != tenant || &self.book != book {
            return Err(BookError::Unauthorized(
                "The reference names another Book or organisation.".into(),
            ));
        }
        if self.descriptor_revision != revision {
            return Err(BookError::Conflict(format!(
                "The Book was read at revision {} and is now at {revision}. Read it again.",
                self.descriptor_revision
            )));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn another_tenant_another_book_or_an_old_revision_is_refused() {
        let book = BookId::parse("b").unwrap();
        let held = BookReference {
            tenant: Some("org".into()),
            book: book.clone(),
            descriptor_revision: 3,
        };
        assert!(held.require_current(Some("org"), &book, 3).is_ok());
        assert!(matches!(
            held.require_current(None, &book, 3),
            Err(BookError::Unauthorized(_))
        ));
        let other = BookId::parse("c").unwrap();
        assert!(matches!(
            held.require_current(Some("org"), &other, 3),
            Err(BookError::Unauthorized(_))
        ));
        assert!(matches!(
            held.require_current(Some("org"), &book, 4),
            Err(BookError::Conflict(_))
        ));
    }
}
