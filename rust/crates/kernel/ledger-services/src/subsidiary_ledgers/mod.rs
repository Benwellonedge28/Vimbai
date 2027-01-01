//! Subsidiary ledgers (what each customer owes, what is owed to each supplier, what each employee is due) read from the domains that
//! keep them, beside the control account that totals them. This crate does not keep a subsidiary ledger and never posts to a control
//! account; it reads both sides at compatible cuts and says how far they agree and how much of each it saw.

pub mod balances;
pub mod completeness;
pub mod control_relationship;
pub mod discrepancy;
pub mod movements;
pub mod reader;
pub mod reference;
pub mod relationship;
pub mod snapshot_binding;
pub mod verification;
pub mod views;

pub use reader::{Member, Subledger};
pub use reference::SubledgerRef;
