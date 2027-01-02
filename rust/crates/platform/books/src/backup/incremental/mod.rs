//! Incremental backups: the changes since a base backup, in a chain back to a full backup. A chain that is broken is
//! refused, not silently replaced with a full backup.

pub mod base_reference;
pub mod change_inventory;
pub mod generation;
pub mod verification;
