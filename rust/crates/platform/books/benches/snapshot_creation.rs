#![forbid(unsafe_code)]
//! Taking a snapshot of a Book with 1,000 journal records; its digest must match the records before it is timed.

mod support;

use std::collections::BTreeMap;

use vimbai_books::container::serialization::records;
use vimbai_books::foundation::book_type::BookTypeId;
use vimbai_books::snapshots::creation::take;

fn main() {
    let bytes = records::write(&support::fixtures::journal("b", "rudo", 1000)).unwrap();
    let digest = vimbai_common::hash::sha256_hex(&bytes);
    let components = BTreeMap::from([("ledger".to_string(), bytes)]);
    let kind = support::fixtures::profile(BookTypeId::Company);
    let book = support::fixtures::book("b");
    assert_eq!(
        take(&book, &kind, 1000, "t", components.clone(), vec![])
            .descriptor
            .parts["ledger"],
        digest
    );
    support::time("snapshot 1,000 records", 200, || {
        take(&book, &kind, 1000, "t", components.clone(), vec![])
    });
}
