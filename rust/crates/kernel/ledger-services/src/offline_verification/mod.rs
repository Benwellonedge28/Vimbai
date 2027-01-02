//! What a device working offline may say about its own records: what it knows confirmed, what it holds as its own unconfirmed work,
//! and what came back rejected or in conflict. A device never confirms its own postings; the ledger does, when it reconnects.

pub mod authority_reference;
pub mod confirmation_status;
pub mod conflicting_history;
pub mod local_balance;
pub mod local_history;
pub mod local_scope;
pub mod local_snapshot;
pub mod pending_movements;
pub mod portable_recovery_evidence;
pub mod reconciliation_evidence;
pub mod rejected_movements;
pub mod unsynchronised_history;
pub mod verification_report;

pub use confirmation_status::Confirmation;
