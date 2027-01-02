//! Closing a period: a preflight and the governed close itself are separate. Reports for the current period never need a
//! close to exist.

pub mod completion;
pub mod integrity_requirements;
pub mod outstanding_approvals;
pub mod pending_transactions;
pub mod readiness;
pub mod reconciliation;
pub mod required_adjustments;
