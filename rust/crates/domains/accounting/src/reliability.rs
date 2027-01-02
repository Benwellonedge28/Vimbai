//! Reliability: retries and recovery driven by evidence. This module is not a second journal and not a second runtime.
//! Restored data with the same totals but different links from source to receipt stays blocked until the links and the
//! original postings reconcile; equal amounts are never taken as verification.

pub mod consistency_checks;
pub mod diagnostics;
pub mod incomplete_work;
pub mod operation_identity;
pub mod projection_rebuild;
pub mod reconciliation_after_recovery;
pub mod recovery_coordinator;
pub mod retry_classification;
