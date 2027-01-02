//! Backing a Book up: a definition of what to back up, a policy saying what it may cover, and a manifest of one backup
//! with the Book's type and lineage as they were. A backup is history; it enables no sync, writer or access.

pub mod definition;
pub mod manifest;
pub mod policy;

pub mod destinations;
pub mod differential;
pub mod full;
pub mod incremental;
pub mod scheduling;
pub mod verification;
