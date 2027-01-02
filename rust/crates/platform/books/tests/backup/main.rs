#![forbid(unsafe_code)]
//! Backup acceptance: full, incremental, differential and collection backups, judged by what they cover and whose it
//! is, not by names and counts.

#[path = "../support/mod.rs"]
mod support;

mod collection;
mod differential;
mod full;
mod incremental;
