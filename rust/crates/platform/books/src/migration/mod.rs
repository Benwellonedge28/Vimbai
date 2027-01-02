//! Migrating Books from older versions: an inventory of the source, a mapping by stable ids, checkpoints, reconciliation
//! of ids and owners as well as counts, a report, and a rollback that records what blocked it. Older tiers stay as
//! written, unknown values round-trip, and no verified history is replaced without evidence linked to it.

pub mod checkpoints;
pub mod component_migration;
pub mod mapping;
pub mod reconciliation;
pub mod report;
pub mod request;
pub mod rollback;
pub mod schema_migration;
pub mod source_inventory;
pub mod validation;
pub mod version_migration;

/// One Book in a migration: its id, its owner, and its type or tier as the source wrote it.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct SourceBook {
    pub id: String,
    pub owner: String,
    pub type_or_tier: String,
}
