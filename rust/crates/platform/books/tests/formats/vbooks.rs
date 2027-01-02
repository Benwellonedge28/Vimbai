//! A snapshot of several Books, one of each profile. Swapping a record between two Books of equal size is caught, and
//! each Book keeps its own records.

use vimbai_books::container::reader::{extraction, opening};
use vimbai_books::container::serialization::records;
use vimbai_books::foundation::book_type::BookTypeId;

use crate::support::*;

#[test]
fn a_record_swapped_between_two_books_is_caught() {
    let mut books = Vec::new();
    for (index, profile_id) in BookTypeId::ALL.iter().enumerate() {
        let id = format!("book-{index}");
        books.push((
            id.clone(),
            container(
                &id,
                profile(*profile_id),
                &[("ledger", journal(&id, "owner", 3))],
                3,
            )
            .1,
        ));
    }
    let rows_of = |bytes: &[u8]| {
        records::read(
            &extraction::extract(&opening::open(bytes).unwrap()).unwrap()["ledger.records"],
        )
        .unwrap()
    };
    let mut a = rows_of(&books[0].1);
    let mut b = rows_of(&books[1].1);
    std::mem::swap(&mut a[0], &mut b[0]);
    assert_eq!(a.len(), b.len());
    let misplaced = a
        .iter()
        .filter(|row| row["book_id"] != serde_json::json!(books[0].0))
        .count();
    assert_eq!(
        misplaced, 1,
        "the swapped record is found by its Book, not by the count"
    );
    for (id, bytes) in &books {
        assert!(rows_of(bytes)
            .iter()
            .all(|row| row["book_id"] == serde_json::json!(id)));
    }
}
