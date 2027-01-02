//! A store keeps one accepted entry per operation in each Book. The same operation again with the same content is the same entry; with
//! other content it is refused.

use std::collections::BTreeMap;

use crate::foundation::errors::LedgerError;
use crate::transaction::idempotency::operation_identity::OperationIdentity;

#[derive(Debug, PartialEq, Eq)]
pub enum Accepted {
    New,
    Same,
}

pub fn accept(
    held: &mut BTreeMap<OperationIdentity, String>,
    operation: OperationIdentity,
    content: &str,
) -> Result<Accepted, LedgerError> {
    match held.get(&operation) {
        Some(existing) if existing == content => Ok(Accepted::Same),
        Some(_) => Err(LedgerError::ConflictingRepeat {
            operation: operation.operation.to_string(),
        }),
        None => {
            held.insert(operation, content.to_owned());
            Ok(Accepted::New)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::foundation::identifiers::{BookId, OperationId};

    #[test]
    fn one_operation_one_entry_per_book() {
        let op = |book: &str| OperationIdentity {
            book: BookId::new(book).unwrap(),
            operation: OperationId::new("op").unwrap(),
        };
        let mut held = BTreeMap::new();
        assert_eq!(accept(&mut held, op("b"), "x"), Ok(Accepted::New));
        assert_eq!(accept(&mut held, op("b"), "x"), Ok(Accepted::Same));
        assert!(accept(&mut held, op("b"), "y").is_err());
        assert_eq!(accept(&mut held, op("c"), "y"), Ok(Accepted::New));
    }
}
