//! A snapshot's reads are exposed as one only when the snapshot is the one asked for, in the Book asked, at the level asked.

use crate::snapshots::consistency_level::Level;
use crate::snapshots::snapshot_reference::SnapshotRef;

pub fn qualified(got: &SnapshotRef, asked: &SnapshotRef, level: Level, wanted: Level) -> bool {
    got == asked && level >= wanted
}
