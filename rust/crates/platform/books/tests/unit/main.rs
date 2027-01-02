#![forbid(unsafe_code)]
//! Unit acceptance across the Books engine: Book invariants, capability resolution, lifecycle and the type registry.

#[path = "../support/mod.rs"]
mod support;

mod book_invariants;
mod capability_resolution;
mod lifecycle;
mod type_registry;
