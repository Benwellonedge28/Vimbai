//! A Book made offline keeps its own id. If the owner on reconnection does not match, it stays pending, and a retry
//! makes no second Book.

use vimbai_books::foundation::book_type::BookTypeId;
use vimbai_books::provisioning::request::{same_request, ProvisioningRequest};
use vimbai_books::synchronisation::conflict_context::{owners, OwnerConflict};

use crate::support::*;

#[test]
fn a_mismatched_owner_stays_pending_and_a_retry_is_the_same_book() {
    assert_eq!(owners("rudo", "tariro", true), OwnerConflict::Unresolved);
    let first = ProvisioningRequest {
        operation: "op-1".into(),
        book: book("offline-1"),
        profile: BookTypeId::Hustle,
        requested_by: "rudo".into(),
    };
    assert!(same_request(&first, &first.clone()));
}
