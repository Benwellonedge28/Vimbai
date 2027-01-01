//! What checking inclusion paths costs. Run with `cargo bench -p vimbai-ledger-core --bench proof_verification`. A path checks against
//! its own root and fails against a root over other leaves.

#![forbid(unsafe_code)]

use std::time::Instant;

use vimbai_common::validation::{WorkBudget, WorkCost};
use vimbai_ledger_core::integrity::merkle::construction::root_of;
use vimbai_ledger_core::integrity::merkle::verification::{inclusion_path, verify_inclusion};

fn main() {
    let leaves: Vec<[u8; 4]> = (0..1024u32).map(u32::to_be_bytes).collect();
    let all: Vec<&[u8]> = leaves.iter().map(|one| one.as_slice()).collect();
    let mut budget = WorkBudget::new(WorkCost {
        work: u64::MAX / 2,
        bytes: u64::MAX / 2,
    });
    let root = root_of(&all, &mut budget).expect("a root");
    let others: Vec<[u8; 4]> = (5000..6024u32).map(u32::to_be_bytes).collect();
    let other_root = root_of(
        &others.iter().map(|one| one.as_slice()).collect::<Vec<_>>(),
        &mut budget,
    )
    .expect("a root");
    let paths: Vec<Vec<[u8; 32]>> = (0..64)
        .map(|i| inclusion_path(&all, i * 16, &mut budget).expect("a path"))
        .collect();
    let started = Instant::now();
    for (i, path) in paths.iter().enumerate() {
        let index = (i * 16) as u64;
        assert_eq!(
            verify_inclusion(index, 1024, all[i * 16], path, &root),
            Ok(true)
        );
        assert_eq!(
            verify_inclusion(index, 1024, all[i * 16], path, &other_root),
            Ok(false)
        );
    }
    println!("128 inclusion checks in {:?}", started.elapsed());
}
