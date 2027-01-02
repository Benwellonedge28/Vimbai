//! Two stores that agree on a total are not equivalent if one of them put a row in the wrong Book.

use vimbai_books::migration::reconciliation::{reconcile, Reconciled};
use vimbai_books::migration::SourceBook;

#[test]
fn the_same_total_with_a_misplaced_row_is_not_equivalent() {
    let row = |id: &str, book: &str| SourceBook {
        id: id.into(),
        owner: book.into(),
        type_or_tier: "ledger".into(),
    };
    let first = [row("r1", "a"), row("r2", "a"), row("r3", "b")];
    let second = [row("r1", "a"), row("r2", "b"), row("r3", "b")];
    assert_eq!(first.len(), second.len());
    assert!(matches!(
        reconcile(&first, &second),
        Reconciled::Blocked { .. }
    ));
}
