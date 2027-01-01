//! Comparing copies of a ledger held in more than one place: each copy's watermark, the stretches missing or in conflict, and, for a
//! transaction across ledgers, each side's outcome. Nothing here replicates or chooses a winner.

pub mod authority_reference;
pub mod checkpoint_comparison;
pub mod conflicting_segments;
pub mod cross_ledger;
pub mod finality_evidence;
pub mod history_comparison;
pub mod missing_segments;
pub mod partition_reference;
pub mod replica_divergence;
pub mod replica_reference;
pub mod replica_snapshot;
pub mod replica_watermark;
pub mod verification_report;
