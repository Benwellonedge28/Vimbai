//! Reconciliation: comparing two independent records (a bank statement and the cash account, a sub-ledger and its control
//! account, two group members) at a pinned cut, reviewing the differences and closing. Bank feeds, posting and outside
//! approvals belong to others. A match is never a posting; a proposed correction still goes through the ledger.

pub mod approval;
pub mod bank;
pub mod completion;
pub mod evidence;
pub mod exceptions;
pub mod intercompany;
pub mod matching;
pub mod session;
pub mod subledger;
pub mod tolerances;
