//! Verifying a snapshot: every part's bytes are hashed and compared with the descriptor before it is shown as verified.

use std::collections::BTreeMap;

use super::component_inventory::{complete, inventory};
use super::descriptor::SnapshotDescriptor;

pub fn verified(descriptor: &SnapshotDescriptor, held: &BTreeMap<String, Vec<u8>>) -> bool {
    complete(&inventory(descriptor, held))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::snapshots::descriptor::sample;

    #[test]
    fn one_changed_part_fails_verification() {
        let mut held: BTreeMap<String, Vec<u8>> = [
            ("ledger".to_string(), b"ledger".to_vec()),
            ("settings".to_string(), b"settings".to_vec()),
        ]
        .into();
        assert!(verified(&sample(), &held));
        held.insert("settings".into(), b"tampered".to_vec());
        assert!(!verified(&sample(), &held));
    }
}
