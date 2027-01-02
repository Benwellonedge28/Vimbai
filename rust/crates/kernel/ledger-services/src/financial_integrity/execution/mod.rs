//! Running checks in order, in batches, with checkpoints and cancellation, and saying how far it got. Running a check never changes
//! the records it checks.

pub mod batch;
pub mod cancellation;
pub mod checkpoint;
pub mod incremental;
pub mod plan;
pub mod progress;
pub mod runner;
