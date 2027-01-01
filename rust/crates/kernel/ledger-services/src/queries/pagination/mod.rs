//! A query's rows a page at a time, each page resuming after the last row of the one before, at the same cut.

pub mod completeness;
pub mod continuation;
pub mod cursor;
pub mod page;
pub mod snapshot_binding;
