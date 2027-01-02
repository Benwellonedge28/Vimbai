//! Checks over a subsidiary ledger before it is compared with its control account, each its own outcome: its balance basis, its
//! coverage, its mapping and its scope.

pub mod balance;
pub mod completeness;
pub mod relationship;
pub mod scope;
