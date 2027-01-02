//! Keeping concurrent work on a Book honest: conflicting edits keep both values, replays add nothing, and every guard
//! checks the generation, revision, snapshot, migration or restoration it was decided against. A restored copy never
//! overrides what is current.

pub mod conflicts;
pub mod consistency;
pub mod generation_guard;
pub mod idempotency;
pub mod migration_guard;
pub mod restoration_guard;
pub mod revision_guard;
pub mod snapshot_guard;
