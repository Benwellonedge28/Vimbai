//! What streaming a long history costs, and that a stream cut short gives no result. Run with
//! `cargo bench -p vimbai-ledger-core --bench streaming_history`. A thousand of a thousand and one entries is incomplete.

#![forbid(unsafe_code)]

use std::time::Instant;

use vimbai_common::validation::{WorkBudget, WorkCost};
use vimbai_ledger_core::performance::streaming_commitments::{streamed_root, StreamedRoot};

fn main() {
    let commitments: Vec<[u8; 32]> = (0..1001u32)
        .map(|n| {
            let mut one = [0u8; 32];
            one[..4].copy_from_slice(&n.to_be_bytes());
            one
        })
        .collect();
    let all: Vec<&[u8]> = commitments.iter().map(|one| one.as_slice()).collect();
    let mut budget = WorkBudget::new(WorkCost {
        work: u64::MAX / 2,
        bytes: u64::MAX / 2,
    });
    let started = Instant::now();
    let whole = streamed_root(&all, 1001, &mut budget).expect("a result");
    let elapsed = started.elapsed();
    assert!(matches!(whole, StreamedRoot::Root(_)));
    let cut = streamed_root(&all[..1000], 1001, &mut budget).expect("a result");
    assert_eq!(
        cut,
        StreamedRoot::Incomplete {
            seen: 1000,
            expected: 1001
        }
    );
    println!("root over 1,001 commitments in {elapsed:?}; 1,000 of 1,001 gives none");
}
