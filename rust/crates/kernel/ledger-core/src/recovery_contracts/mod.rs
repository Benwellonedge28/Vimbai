//! What a recovery must show before the ledger is trusted again. Database and Ledger Services run recoveries.

pub mod backup_manifest_binding;
pub mod corrupted_history;
pub mod divergent_history;
pub mod failure_classification;
pub mod missing_history;
pub mod recovery_boundary;
pub mod restoration_requirements;
