//! Restoring a Book as it was at a point in time: find the cut on that Book and generation, resolve the chain of
//! backups that reach it, and rebuild it.

pub mod chain_resolution;
pub mod checkpoint;
pub mod reconstruction;
