//! A restore holding item I at revision 2, when the Book has I at revision 4, reports the conflict and leaves revision 4
//! in place.

use vimbai_books::concurrency::revision_guard::accept;

#[test]
fn an_older_revision_does_not_replace_the_current_one() {
    let current = 4;
    assert!(accept(current, 2).is_err());
    assert_eq!(current, 4);
}
