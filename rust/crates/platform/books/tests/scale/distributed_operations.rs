//! Three workers report overlapping operations. The total is the distinct operations, not the sum of the reports.

use std::collections::BTreeSet;
use std::sync::{Arc, Mutex};
use std::thread;

use vimbai_books::concurrency::idempotency::Seen;

#[test]
fn overlapping_reports_count_once() {
    let seen = Arc::new(Mutex::new(Seen::default()));
    let distinct = Arc::new(Mutex::new(BTreeSet::new()));
    let workers: Vec<_> = [
        vec!["op-1", "op-2"],
        vec!["op-2", "op-3"],
        vec!["op-3", "op-1"],
    ]
    .into_iter()
    .map(|ops| {
        let (seen, distinct) = (Arc::clone(&seen), Arc::clone(&distinct));
        thread::spawn(move || {
            for op in ops {
                if seen.lock().unwrap().first_time("book-b", op) {
                    distinct.lock().unwrap().insert(op.to_string());
                }
            }
        })
    })
    .collect();
    for worker in workers {
        worker.join().unwrap();
    }
    assert_eq!(distinct.lock().unwrap().len(), 3);
}
