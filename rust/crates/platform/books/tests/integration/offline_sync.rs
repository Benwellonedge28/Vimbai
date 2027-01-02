//! The same offline operation seen twice without an answer is one pending item, not two.

use vimbai_books::concurrency::idempotency::Seen;
use vimbai_books::synchronisation::offline_import::{changes_book, OfflineWork};

#[test]
fn a_repeated_operation_is_one_pending_item() {
    let mut seen = Seen::default();
    assert!(seen.first_time("book-b", "op-O"));
    assert!(!seen.first_time("book-b", "op-O"));
    assert!(!changes_book(&OfflineWork {
        operation: "op-O".into(),
        source_edition: 1,
        accepted: false
    }));
}
