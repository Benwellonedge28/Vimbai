//! A snapshot on the device from generation 3, when the Book is at 4, is shown as the older copy it is and does not
//! replace the current Book.

use vimbai_books::synchronisation::book_generation::accept;

#[test]
fn an_older_generation_is_not_current() {
    assert!(accept(4, 3).is_err());
}
