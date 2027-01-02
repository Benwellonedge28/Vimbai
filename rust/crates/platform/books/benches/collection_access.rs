#![forbid(unsafe_code)]
//! Looking up records in a collection of 1,200: the lookup must agree with the full list id for id before it is timed.

mod support;

use std::collections::BTreeSet;

use vimbai_books::collections::collection::Collection;

fn main() {
    let mut receipts = Collection::new("receipts", &support::fixtures::book("b"), "rudo");
    receipts.records = (1..=1200).map(|n| format!("r{n:04}")).collect();
    let reference: BTreeSet<String> = (1..=1200).map(|n| format!("r{n:04}")).collect();
    assert_eq!(receipts.records, reference);
    support::time("look up 1,200 records", 200, || {
        reference
            .iter()
            .filter(|id| receipts.records.contains(*id))
            .count()
    });
}
