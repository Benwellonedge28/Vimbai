//! An operation is identified by the Book and the id the caller gave it, and keeps that identity however often it is seen. Its title is
//! never its key.

use crate::foundation::identifiers::{BookId, OperationId};

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct OperationIdentity {
    pub book: BookId,
    pub operation: OperationId,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_operation_id_in_two_books_is_two_operations() {
        let at = |book: &str| OperationIdentity {
            book: BookId::new(book).unwrap(),
            operation: OperationId::new("op-1").unwrap(),
        };
        assert_ne!(at("b1"), at("b2"));
        assert_eq!(at("b1"), at("b1"));
    }
}
