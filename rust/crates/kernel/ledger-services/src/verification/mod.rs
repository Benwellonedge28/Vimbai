//! Verifying a particular thing (an account, an entry, a balance, a reversal, a reconciliation, a snapshot, a proof) by a planned set
//! of checks, each answered pass, fail, not run, unavailable or withheld, and a grade set by the mandatory ones. The financial rules
//! are the ledger kernel's; this runs them and reports.

pub mod account_verification;
pub mod assurance_level;
pub mod balance_verification;
pub mod checkpoint_verification;
pub mod coverage;
pub mod evidence_reader;
pub mod history_verification;
pub mod journal_verification;
pub mod limitations;
pub mod portable_verification;
pub mod proof_verification;
pub mod reconciliation_verification;
pub mod report;
pub mod request;
pub mod result;
pub mod reversal_verification;
pub mod snapshot_verification;
pub mod transaction_verification;
pub mod verification_plan;

pub use result::{Outcome, VerificationResult};
