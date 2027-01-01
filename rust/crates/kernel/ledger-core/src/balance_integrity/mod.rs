//! Balances kept up to date without reading the whole journal: a snapshot of every account's balance at a point in the history, moved
//! forward by only the entries after it, and checked against the entries themselves whenever asked. A kept balance is derived, never a
//! source of truth: when it and the entries disagree, the entries win.

pub mod balance_reference;
pub mod closing_balance;
pub mod control_totals;
pub mod discrepancy;
pub mod exact_delta;
pub mod movement;
pub mod opening_balance;
pub mod projection_contract;
pub mod running_balance;
pub mod snapshot_contract;
pub mod trial_balance_constraints;
pub mod verification;

pub use running_balance::{balances_of, BalanceKey, Balances};
pub use snapshot_contract::{advance, snapshot, BalanceSnapshot};
pub use verification::verify_snapshot;
