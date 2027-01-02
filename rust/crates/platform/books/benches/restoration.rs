#![forbid(unsafe_code)]
//! Restoring a snapshot: it has to bring back the same three records it was taken with before it is timed.

mod support;

use vimbai_books::container::reader::{extraction, opening};
use vimbai_books::container::serialization::records;
use vimbai_books::foundation::book_type::BookTypeId;

fn main() {
    let rows = support::fixtures::journal("b", "rudo", 3);
    let (_, bytes) = support::fixtures::container(
        "b",
        support::fixtures::profile(BookTypeId::Household),
        &[("ledger", rows.clone())],
        3,
    );
    let restore = || {
        records::read(
            &extraction::extract(&opening::open(&bytes).unwrap()).unwrap()["ledger.records"],
        )
        .unwrap()
    };
    assert_eq!(restore(), rows);
    support::time("restore a 3-record Book", 2_000, restore);
}
