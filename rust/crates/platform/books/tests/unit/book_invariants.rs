//! The same owner changing a Hustle's type keeps the Book and its history; a separately created Company starts with
//! none of its debts, assets or members.

use vimbai_books::membership::participants::{book_after, carries_over_on_new_owner};
use vimbai_books::ownership::continuity::{after_change, Continuity};

use crate::support::*;

#[test]
fn a_type_change_keeps_the_book_and_a_new_company_starts_clean() {
    let hustle = book("hustle-1");
    assert_eq!(after_change(true), Continuity::SameBook);
    assert_eq!(book_after(&hustle, true), hustle);
    assert_ne!(book_after(&hustle, false), hustle);
    assert!(!carries_over_on_new_owner());
}
