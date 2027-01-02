//! Checking a restored copy of a Book against its source before anyone switches to it: the same entries, accounts, balances,
//! history and links, at the same cut, with every difference named. Whether to switch is its owner's decision, not this module's.

pub mod activation_evidence;
pub mod checkpoint_comparison;
pub mod divergence;
pub mod duplicate_records;
pub mod missing_records;
pub mod projection_rebuild_verification;
pub mod recovery_context;
pub mod recovery_reference;
pub mod recovery_report;
pub mod replay_verification;
pub mod restored_accounts;
pub mod restored_balances;
pub mod restored_documents;
pub mod restored_evidence;
pub mod restored_history;
pub mod restored_relationships;
pub mod source_comparison;

pub use recovery_report::{compare, RecoveryReport};
