//! A context is checked whole before anything is read: every part must speak to the same Book and scope, so no read is started under
//! a mixture of two.

use crate::context::book_context::BookContext;
use crate::context::snapshot_context::SnapshotContext;
use crate::foundation::{ServiceError, ServiceScope};

pub fn check(
    scope: &ServiceScope,
    book: &BookContext,
    snapshot: &SnapshotContext,
) -> Result<(), ServiceError> {
    if scope.book != book.id {
        return Err(ServiceError::Refused(format!(
            "the request is for {} but its Book context is {}",
            scope.book, book.id
        )));
    }
    if snapshot.mismatch() {
        return Err(ServiceError::IncompatibleCut);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_context_whose_parts_speak_of_two_books_is_refused_before_anything_is_read() {
        let scope = ServiceScope::book("t", "b1").unwrap();
        let book = BookContext::new("b2", "Shop", 1).unwrap();
        let snapshot = SnapshotContext {
            expected: None,
            observed: Some("c1".into()),
        };
        assert!(check(&scope, &book, &snapshot).is_err());
        assert!(check(
            &scope,
            &BookContext::new("b1", "Shop", 1).unwrap(),
            &snapshot
        )
        .is_ok());
    }
}
