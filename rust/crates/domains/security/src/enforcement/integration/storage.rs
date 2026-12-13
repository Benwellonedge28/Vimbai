//! Find whether the Book has an active protection head.

use vimbai_store::{Graph, StoreError};

/// A storage failure is distinct from an absent authority.
pub fn book_protection_exists(
    graph: &(impl Graph + ?Sized),
    book_id: &str,
) -> Result<bool, StoreError> {
    graph.store_journal_protection_exists(book_id)
}
