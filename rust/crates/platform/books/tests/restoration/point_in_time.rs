//! The opening balance differs between two dated snapshots; asking for a date returns that date's value only.

use std::collections::BTreeMap;

use vimbai_books::restoration::point_in_time::checkpoint::{at_or_before, Cut};
use vimbai_books::restoration::point_in_time::reconstruction::rebuild;

#[test]
fn a_date_gets_its_own_edition() {
    let cut = |at: &str, seq| Cut {
        book: "b".into(),
        generation: 1,
        at: at.into(),
        through_sequence: seq,
    };
    let cuts = [cut("2026-12-31", 10), cut("2027-01-31", 20)];
    assert_eq!(
        at_or_before(&cuts, "b", 1, "2027-01-15")
            .unwrap()
            .through_sequence,
        10
    );
    let december: BTreeMap<String, String> = [("opening".into(), "100.00".into())].into();
    let january: BTreeMap<String, String> = [("opening".into(), "150.00".into())].into();
    assert_eq!(
        rebuild(std::slice::from_ref(&december))["opening"],
        "100.00"
    );
    assert_eq!(rebuild(&[december, january])["opening"], "150.00");
}
