//! Reconciling two sources of the same money, such as a bank statement and the cash book: rows matched by id, reference, amount and
//! date, each match with the evidence for it, every row left over given a named disposition, and the work kept in a session that can
//! stop and resume. Nothing here posts, settles or clears; a tie between candidates goes to a person.

pub mod completeness;
pub mod consistency;
pub mod context;
pub mod discrepancies;
pub mod evidence;
pub mod matching;
pub mod reconciliation_reference;
pub mod request;
pub mod result;
pub mod session;
pub mod sessions;
pub mod tolerance_policy;
pub mod variance;
pub mod verification;

pub use matching::candidate::Row;
pub use request::ReconciliationRequest;
pub use result::ReconciliationOutcome;
