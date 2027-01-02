//! Limits on where a capability may act. Being allowed to use a capability does not widen what it may touch: an action
//! stays inside the Book, the records and the amount it was granted for.

use crate::errors::BookError;
use crate::foundation::identity::BookId;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Scope {
    pub book: BookId,
    /// Record kinds the action may touch.
    pub records: Vec<String>,
}

/// Check one action against its scope.
pub fn within(scope: &Scope, book: &BookId, record: &str) -> Result<(), BookError> {
    if &scope.book != book {
        return Err(BookError::Unauthorized(
            "The action was granted for another Book.".into(),
        ));
    }
    if !scope.records.iter().any(|allowed| allowed == record) {
        return Err(BookError::Unauthorized(format!(
            "The action may not touch {record} records."
        )));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_granted_capability_stays_in_its_scope() {
        let book = BookId::parse("b").unwrap();
        let scope = Scope {
            book: book.clone(),
            records: vec!["invoice".into()],
        };
        assert!(within(&scope, &book, "invoice").is_ok());
        assert!(within(&scope, &book, "payroll").is_err());
        assert!(within(&scope, &BookId::parse("c").unwrap(), "invoice").is_err());
    }
}
