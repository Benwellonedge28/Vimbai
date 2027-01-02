//! What Books hands to sync and takes back: the Book's generation, change manifests and delta packages cut at a
//! checkpoint, the context of a conflict, offline imports and reconciliation. The sync owner carries the messages;
//! Books never decides membership, and old offline rows are history, not authority to sync.

pub mod book_generation;
pub mod change_manifest;
pub mod checkpoint;
pub mod compatibility;
pub mod component_changes;
pub mod conflict_context;
pub mod delta_package;
pub mod offline_import;
pub mod reconciliation;
