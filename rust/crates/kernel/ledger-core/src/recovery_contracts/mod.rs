//! What a recovery must show before the ledger is trusted again. Database and Ledger Services run recoveries.

pub mod activation_verification;
pub mod backup_manifest_binding;
pub mod corrupted_history;
pub mod divergent_history;
pub mod failure_classification;
pub mod history_reconstruction;
pub mod last_verified_state;
pub mod missing_history;
pub mod recovery_boundary;
pub mod replay_equivalence;
pub mod replay_requirements;
pub mod restoration_requirements;
pub mod snapshot_verification;
