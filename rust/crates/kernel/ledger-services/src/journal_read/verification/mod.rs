//! Checks over a read, before it is trusted: it is of the caller's Book, it has the shape an entry must have, it covers what it
//! claims, and any evidence it carries speaks to the same Book and cut.

pub mod completeness;
pub mod evidence;
pub mod scope;
pub mod structure;
