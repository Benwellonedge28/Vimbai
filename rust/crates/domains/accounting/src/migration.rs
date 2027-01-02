//! Migrating accounting from another system: everything is staged and verified first. Live reporting and posting do not
//! change until an approved promotion; a migration with even one reconciliation gate unmet stays blocked, and the old
//! system keeps writing.

pub mod accounting_mapping;
pub mod cutover;
pub mod historical_balances;
pub mod historical_transactions;
pub mod opening_position;
pub mod reconciliation;
pub mod verification;
