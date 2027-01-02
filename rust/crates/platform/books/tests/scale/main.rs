#![forbid(unsafe_code)]
//! Scale acceptance: large Books and collections, streaming and work spread over many workers, checked record by record
//! and owner by owner rather than by counts.

#[path = "../support/mod.rs"]
mod support;

mod distributed_operations;
mod large_books;
mod large_collections;
mod streaming;
