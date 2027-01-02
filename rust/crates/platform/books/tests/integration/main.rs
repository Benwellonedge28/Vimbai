#![forbid(unsafe_code)]
//! Integration acceptance: how Books reads the answers of accounting, the database, documents, identity, the ledger,
//! offline sync and tenancy, taking none of them as more than they say.

#[path = "../support/mod.rs"]
mod support;

mod accounting;
mod database;
mod documents;
mod identity;
mod ledger;
mod offline_sync;
mod tenancy;
