//! What a snapshot holds, component by component. A component the descriptor names and the snapshot lacks is reported
//! as missing, and the snapshot as incomplete.

use std::collections::BTreeMap;

use super::descriptor::SnapshotDescriptor;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Part {
    Held,
    Missing,
    Changed,
}

pub fn inventory(
    descriptor: &SnapshotDescriptor,
    held: &BTreeMap<String, Vec<u8>>,
) -> BTreeMap<String, Part> {
    descriptor
        .parts
        .iter()
        .map(|(name, digest)| {
            let part = match held.get(name) {
                None => Part::Missing,
                Some(bytes) if &vimbai_common::hash::sha256_hex(bytes) == digest => Part::Held,
                Some(_) => Part::Changed,
            };
            (name.clone(), part)
        })
        .collect()
}

pub fn complete(inventory: &BTreeMap<String, Part>) -> bool {
    !inventory.is_empty() && inventory.values().all(|part| *part == Part::Held)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::snapshots::descriptor::sample;

    #[test]
    fn an_absent_component_makes_it_incomplete() {
        let held: BTreeMap<String, Vec<u8>> = [("ledger".to_string(), b"ledger".to_vec())].into();
        let found = inventory(&sample(), &held);
        assert_eq!(found["settings"], Part::Missing);
        assert!(!complete(&found));
        let all: BTreeMap<String, Vec<u8>> = [
            ("ledger".to_string(), b"ledger".to_vec()),
            ("settings".to_string(), b"settings".to_vec()),
        ]
        .into();
        assert!(complete(&inventory(&sample(), &all)));
    }
}
