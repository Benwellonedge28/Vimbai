#![forbid(unsafe_code)]
//! Migration acceptance: older Books, memberships and types come across by id and owner, and older labels stay as
//! they were.

#[path = "../support/mod.rs"]
mod support;

mod compatibility;
mod legacy_books;
mod legacy_membership;
mod legacy_types;
