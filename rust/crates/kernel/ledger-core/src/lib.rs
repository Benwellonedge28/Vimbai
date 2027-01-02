#![forbid(unsafe_code)]
//! Vimbai's trusted ledger kernel.
//!
//! 100% safe Rust: no `unsafe` blocks anywhere in this crate. That is enforced by the compiler through
//! `#![forbid(unsafe_code)]` below, not by a grep in CI as this note used to claim - the attribute was missing, so
//! the promise rested on nothing. Every other crate in the workspace carries it too.
//!
//! The rebuilt kernel (P17) posts through one door, `posting::validate_posting`: scope, the same operation sent twice, double
//! entry within six decimal places, whole reversals only, and a format 1 commitment that links each entry to the one before it in its
//! Book. The modules below it keep their old names while their callers move.
//!
//! Three guarantees, matching Vimbai's standing ledger rules:
//! 1. `double_entry` - every journal entry balances, every line is a real
//!    single-sided movement.
//! 2. `hash_chain` - every entry is hash-stamped over its predecessor's
//!    stamp, making the ledger tamper-evident. Entries are immutable;
//!    corrections happen via reversing entries only.
//! 3. `reversal` - a reversing entry must be the exact mirror of the
//!    entry it reverses, and each entry carries at most one reversal.

pub mod accounting_constraints;
pub mod analytics;
pub mod balance_integrity;
pub mod canonicalisation;
pub mod compatibility;
pub mod concurrency_contracts;
pub mod corrections;
pub mod currency;
pub mod diagnostics;
pub mod dimensions;
pub mod distributed_contracts;
pub mod double_entry;
pub mod foundation;
pub mod hash_chain;
pub mod integrity;
pub mod interoperability;
pub mod invariants;
pub mod journal;
pub mod model;
pub mod monetary;
pub mod offline_contracts;
pub mod performance;
pub mod period_constraints;
pub mod persistence_contracts;
pub mod posting;
pub mod reconciliation_contracts;
pub mod recovery_contracts;
pub mod resource_management;
pub mod reversal;
pub mod security_contracts;
pub mod temporal;
pub mod transaction;
pub mod validation;
pub mod verification;

#[cfg(test)]
mod tests;

pub use double_entry::{
    validate_lines, validate_money_lines, JournalLine, ValidationError as DoubleEntryError,
};
pub use hash_chain::{
    chain_state_from_digests, compute_entry_hash, genesis_stamp, ChainReport, ChainState,
    EntryDigest, GENESIS_HASH,
};
pub use reversal::{check_reversal, ReversalCheck};
