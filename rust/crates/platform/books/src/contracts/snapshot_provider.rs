//! A Book's snapshots, as their owner keeps them. A snapshot is complete only when every part its manifest names is
//! there; a manifest on its own is an incomplete snapshot.

use std::collections::BTreeSet;

use super::Outcome;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SnapshotHolding {
    /// The parts the manifest says the snapshot has.
    pub manifest: BTreeSet<String>,
    /// The parts actually held.
    pub held: BTreeSet<String>,
}

pub trait SnapshotProvider {
    fn holding(&self, snapshot: &str) -> Outcome<SnapshotHolding>;
}

/// Whether a snapshot is complete: every named part held, and at least one named.
pub fn complete(holding: &SnapshotHolding) -> bool {
    !holding.manifest.is_empty() && holding.manifest.is_subset(&holding.held)
}

/// The parts still missing.
pub fn missing(holding: &SnapshotHolding) -> Vec<String> {
    holding
        .manifest
        .difference(&holding.held)
        .cloned()
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn metadata_without_the_archive_is_incomplete() {
        let manifest: BTreeSet<String> = ["manifest".to_string(), "ledger".to_string()].into();
        let only_metadata = SnapshotHolding {
            manifest: manifest.clone(),
            held: ["manifest".to_string()].into(),
        };
        assert!(!complete(&only_metadata));
        assert_eq!(missing(&only_metadata), ["ledger"]);
        assert!(complete(&SnapshotHolding {
            manifest: manifest.clone(),
            held: manifest
        }));
    }
}
