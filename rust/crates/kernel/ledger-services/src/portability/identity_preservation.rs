//! Each id keeps its id in the copy. Two source ids mapped to one target id is a collision and blocks the move.

use std::collections::BTreeMap;

pub fn collisions(mapping: &[(String, String)]) -> Vec<String> {
    let mut by_target: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    for (source, target) in mapping {
        by_target
            .entry(target.as_str())
            .or_default()
            .push(source.as_str());
    }
    by_target
        .into_iter()
        .filter(|(_, sources)| sources.len() > 1)
        .map(|(target, _)| target.to_owned())
        .collect()
}
