//! Differential backups: everything that changed since one chosen baseline snapshot, not since the latest increment.

pub mod base_snapshot;
pub mod difference;
pub mod generation;
