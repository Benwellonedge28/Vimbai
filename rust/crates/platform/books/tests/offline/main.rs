#![forbid(unsafe_code)]
//! Offline acceptance: creating, exporting and restoring Books with no connection, and removable storage.

#[path = "../support/mod.rs"]
mod support;

mod creation;
mod encrypted_export;
mod offline_restoration;
mod removable_storage;
