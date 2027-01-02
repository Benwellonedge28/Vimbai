//! A snapshot verified: the one asked for, at the level asked.

use crate::snapshots::consistency_level::Level;
use crate::snapshots::snapshot_reference::SnapshotRef;
use crate::snapshots::verification::qualified;
use crate::verification::result::Outcome;

pub fn verify(got: &SnapshotRef, asked: &SnapshotRef, level: Level, wanted: Level) -> Outcome {
    if qualified(got, asked, level, wanted) {
        Outcome::Pass
    } else {
        Outcome::Fail("the snapshot read is not the one asked for".into())
    }
}
