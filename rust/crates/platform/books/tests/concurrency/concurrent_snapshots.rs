//! Two snapshots taken at versions 6 and 7, finishing in the opposite order, each keep their own version and records.

use std::collections::BTreeMap;
use std::thread;

use vimbai_books::foundation::book_type::BookTypeId;
use vimbai_books::snapshots::creation::take;

use crate::support::*;

#[test]
fn each_snapshot_keeps_its_own_cut() {
    let handles: Vec<_> = [(7, 0u64), (6, 20u64)]
        .into_iter()
        .map(|(version, delay)| {
            thread::spawn(move || {
                thread::sleep(std::time::Duration::from_millis(delay));
                let rows = vimbai_books::container::serialization::records::write(&journal(
                    "b", "u", version,
                ))
                .unwrap();
                take(
                    &book("b"),
                    &profile(BookTypeId::Personal),
                    version,
                    "t",
                    BTreeMap::from([("ledger".to_string(), rows)]),
                    vec![],
                )
            })
        })
        .collect();
    let mut snapshots: Vec<_> = handles
        .into_iter()
        .map(|handle| handle.join().unwrap())
        .collect();
    snapshots.sort_by_key(|one| one.descriptor.through_sequence);
    assert_eq!(snapshots[0].descriptor.through_sequence, 6);
    assert_eq!(snapshots[1].descriptor.through_sequence, 7);
    assert_ne!(
        snapshots[0].descriptor.parts["ledger"],
        snapshots[1].descriptor.parts["ledger"]
    );
}
