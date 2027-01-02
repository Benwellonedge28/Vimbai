//! A Book container keeps its owner and type whatever its label, and an import is judged by records and owners, never
//! by size or how it renders.

use vimbai_books::container::reader::{extraction, opening};
use vimbai_books::container::serialization::records;
use vimbai_books::foundation::book_type::BookTypeId;
use vimbai_books::migration::reconciliation::{reconcile, Reconciled};
use vimbai_books::migration::SourceBook;

use crate::support::*;

#[test]
fn a_changed_owner_with_the_same_size_is_not_the_same_book() {
    let (_, original) = container(
        "b",
        profile(BookTypeId::Hustle),
        &[("ledger", journal("b", "rudo", 5))],
        5,
    );
    let (_, changed) = container(
        "b",
        profile(BookTypeId::Hustle),
        &[("ledger", journal("b", "tarr", 5))],
        5,
    );
    assert_eq!(original.len(), changed.len());

    let rows = |bytes: &[u8]| {
        let opened = opening::open(bytes).unwrap();
        records::read(&extraction::extract(&opened).unwrap()["ledger.records"]).unwrap()
    };
    let as_books = |rows: Vec<serde_json::Value>| {
        rows.iter()
            .map(|row| SourceBook {
                id: row["id"].as_str().unwrap().into(),
                owner: row["owner"].as_str().unwrap().into(),
                type_or_tier: "hustle".into(),
            })
            .collect::<Vec<_>>()
    };
    let before = as_books(rows(&original));
    let after = as_books(rows(&changed));
    assert!(matches!(
        reconcile(&before, &after),
        Reconciled::Blocked { .. }
    ));
    assert_eq!(reconcile(&before, &before.clone()), Reconciled::Matched);
}

#[test]
fn the_type_travels_as_its_id_not_its_label() {
    let (_, bytes) = container(
        "b",
        profile(BookTypeId::SoleTrader),
        &[("ledger", journal("b", "u", 1))],
        1,
    );
    let opened = opening::open(&bytes).unwrap();
    assert_eq!(
        opened.manifest.book.classification,
        profile(BookTypeId::SoleTrader)
    );
}
