//! Snapshots of a Book: what it held at a cut, component by component, with the digest of each part. Restoring data
//! from a snapshot and being allowed to write are separate things; grants are never restored from a backup, and edits
//! that had not synced come back as pending, to be reconciled by their own operation ids.

pub mod checkpoints;
pub mod component_inventory;
pub mod consistency;
pub mod creation;
pub mod descriptor;
pub mod historical;
pub mod history;
pub mod immutable_view;
pub mod incremental;
pub mod verification;
