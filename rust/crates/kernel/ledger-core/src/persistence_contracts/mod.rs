//! What the ledger needs of a store. Database keeps these promises and tests them; the kernel states them.

pub mod append_contract;
pub mod atomic_commit;
pub mod corruption_evidence;
pub mod durability_requirements;
pub mod history_completeness;
pub mod immutable_record;
pub mod migration_requirements;
pub mod predecessor_requirements;
pub mod projection_consistency;
pub mod sequence_requirements;
pub mod snapshot_contract;
pub mod uniqueness_requirements;
pub mod verification;
