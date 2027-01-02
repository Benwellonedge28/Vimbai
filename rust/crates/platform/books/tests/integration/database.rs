//! A local insert of revision 4 without the Book's acceptance receipt is not revision 4 accepted.

use vimbai_books::contracts::storage_provider::{receipt, StorageProvider, WriteAnswer};
use vimbai_books::contracts::Outcome;

struct InsertedButUnconfirmed;

impl StorageProvider for InsertedButUnconfirmed {
    fn write(&mut self, _: &str, _: &[u8]) -> Outcome<WriteAnswer> {
        Outcome::Unqualified("inserted locally; no acceptance receipt".into())
    }
    fn advertises_idempotency(&self) -> bool {
        true
    }
}

#[test]
fn an_insert_is_not_an_acceptance() {
    assert!(receipt(&mut InsertedButUnconfirmed, "book-b-rev-4", b"{}").is_err());
}
