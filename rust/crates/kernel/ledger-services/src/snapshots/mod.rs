//! Reading several things at one cut, so they agree with each other. What isolation the database gives is its to say; this keeps the
//! cut, the scope and the grade actually obtained beside what was read.

pub mod balance_snapshot;
pub mod completeness;
pub mod consistency_level;
pub mod descriptor;
pub mod historical_snapshot;
pub mod integrity_snapshot;
pub mod projection_snapshot;
pub mod reader;
pub mod reconciliation_snapshot;
pub mod request;
pub mod scope_binding;
pub mod sequence_boundary;
pub mod snapshot_reference;
pub mod temporal_boundary;
pub mod verification;

pub use snapshot_reference::SnapshotRef;
