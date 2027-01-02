//! Two large collections of equal size in different Books: losing the last page leaves one incomplete, and swapping
//! them between Books is refused.

use std::collections::BTreeSet;

use vimbai_books::collections::collection::Collection;
use vimbai_books::collections::manifest::complete;
use vimbai_books::collections::verification::verified;

use crate::support::*;

#[test]
fn a_lost_page_and_a_swapped_link_are_both_caught() {
    let records: BTreeSet<String> = (1..=1000).map(|n| format!("r{n}")).collect();
    let mut a = Collection::new("receipts", &book("a"), "rudo");
    a.records = records.clone();
    let mut b = Collection::new("receipts", &book("b"), "tariro");
    b.records = records.clone();
    let lost_page: BTreeSet<String> = records.iter().take(900).cloned().collect();
    assert!(!complete(&records, &lost_page));
    let swapped = [
        Collection {
            book: book("b"),
            ..a.clone()
        },
        Collection {
            book: book("a"),
            ..b.clone()
        },
    ];
    assert!(!verified(&[a.clone(), b.clone()], &swapped));
    assert!(!verified(&[a, b], &[]));
}
