//! A Book's life: created, active, suspended, closed, archived, restored, reopened, and disposed of only on the
//! lifecycle owner's confirmation. One engine serves all six profiles; older tiers stay as written and an unknown type
//! is unresolved, never Personal. Moving a Book through its life never posts to the ledger, closes a period or removes
//! history, and history stays with the Book and owner it was recorded for.

pub mod activation;
pub mod archival;
pub mod closure;
pub mod creation;
pub mod disposal;
pub mod evidence;
pub mod guards;
pub mod reactivation;
pub mod reopening;
pub mod restoration;
pub mod states;
pub mod suspension;
pub mod transitions;
