//! A Book with 501 records: a copy interrupted near the end is incomplete, and a full copy with one owner changed is
//! refused though every count matches.

use vimbai_books::container::reader::{extraction, opening};
use vimbai_books::container::serialization::records;
use vimbai_books::foundation::book_type::BookTypeId;
use vimbai_books::migration::reconciliation::{reconcile, Reconciled};
use vimbai_books::migration::SourceBook;

use crate::support::*;

#[test]
fn five_hundred_and_one_records_are_checked_one_by_one() {
    let rows = journal("big", "rudo", 501);
    let (_, bytes) = container(
        "big",
        profile(BookTypeId::Company),
        &[("ledger", rows.clone())],
        501,
    );
    let read = records::read(
        &extraction::extract(&opening::open(&bytes).unwrap()).unwrap()["ledger.records"],
    )
    .unwrap();
    assert_eq!(read, rows);

    let as_books = |rows: &[serde_json::Value]| {
        rows.iter()
            .map(|row| SourceBook {
                id: row["id"].as_str().unwrap().into(),
                owner: row["owner"].as_str().unwrap().into(),
                type_or_tier: "company".into(),
            })
            .collect::<Vec<_>>()
    };
    let source = as_books(&rows);
    assert!(matches!(
        reconcile(&source, &source[..500]),
        Reconciled::Blocked { .. }
    ));
    let mut swapped = source.clone();
    swapped[250].owner = "tariro".into();
    assert!(
        matches!(reconcile(&source, &swapped), Reconciled::Blocked { wrong } if wrong == ["big-e251"])
    );
}
