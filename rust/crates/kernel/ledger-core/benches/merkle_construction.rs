//! What building a Merkle root costs, whole and leaf by leaf. Run with `cargo bench -p vimbai-ledger-core --bench merkle_construction`.
//! Both ways give the same root over 1,001 leaves; without the last leaf the root differs.

#![forbid(unsafe_code)]

use std::time::Instant;

use vimbai_common::validation::{WorkBudget, WorkCost};
use vimbai_ledger_core::integrity::merkle::construction::root_of;
use vimbai_ledger_core::integrity::merkle::incremental::Edge;

fn main() {
    let leaves: Vec<[u8; 4]> = (0..1001u32).map(u32::to_be_bytes).collect();
    let all: Vec<&[u8]> = leaves.iter().map(|one| one.as_slice()).collect();
    let mut budget = WorkBudget::new(WorkCost {
        work: u64::MAX / 2,
        bytes: u64::MAX / 2,
    });
    let started = Instant::now();
    let whole = root_of(&all, &mut budget).expect("a root");
    let built = started.elapsed();
    let started = Instant::now();
    let mut edge = Edge::default();
    for one in &all {
        edge.push(one);
    }
    let grown = started.elapsed();
    assert_eq!(edge.root(), Some(whole));
    assert_ne!(root_of(&all[..1000], &mut budget).expect("a root"), whole);
    println!("1,001 leaves: built whole in {built:?}, grown leaf by leaf in {grown:?}, same root");
}
