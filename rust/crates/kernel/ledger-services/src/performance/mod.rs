//! Making reads faster without changing what they return: batched and indexed lookups, incremental totals, reused snapshots, and
//! measurements that say what they measured. A faster path reads the same Book at the same cut, or it is not taken.

pub mod batch_lookup;
pub mod incremental_aggregation;
pub mod incremental_reconciliation;
pub mod incremental_verification;
pub mod indexed_lookup;
pub mod memory_efficiency;
pub mod performance_evidence;
pub mod projection_selection;
pub mod query_cost;
pub mod query_planning;
pub mod result_streaming;
pub mod reusable_snapshot;
pub mod streaming_aggregation;
