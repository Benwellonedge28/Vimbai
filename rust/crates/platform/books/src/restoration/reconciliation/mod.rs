//! Reconciling a restore with what already exists: an existing Book, a newer generation, or ids that do not match.
//! None of these is permission to overwrite.

pub mod existing_book;
pub mod generation_conflicts;
pub mod identity_conflicts;
pub mod result;
