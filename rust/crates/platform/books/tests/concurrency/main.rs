#![forbid(unsafe_code)]
//! Concurrency acceptance: snapshots, key rotations, restorations and creations that overlap.

#[path = "../support/mod.rs"]
mod support;

mod concurrent_snapshots;
mod key_rotation_conflicts;
mod restoration_conflicts;
mod simultaneous_creation;
