//! Languages that would fall back to themselves.

use std::collections::{BTreeMap, BTreeSet};

use crate::locales::{LocaleDefinition, LocaleId};

/// The first loop of fallbacks found, in order, or none. Each language has at most one parent, so following parents from each
/// language finds every loop.
pub(crate) fn find_cycle(held: &BTreeMap<LocaleId, LocaleDefinition>) -> Option<Vec<LocaleId>> {
    let mut cleared: BTreeSet<&LocaleId> = BTreeSet::new();
    for start in held.keys() {
        let mut path: Vec<&LocaleId> = Vec::new();
        let mut at = Some(start);
        while let Some(id) = at {
            if cleared.contains(id) {
                break;
            }
            if let Some(from) = path.iter().position(|one| *one == id) {
                let mut cycle: Vec<LocaleId> =
                    path[from..].iter().map(|one| (*one).clone()).collect();
                cycle.push(id.clone());
                return Some(cycle);
            }
            path.push(id);
            at = held.get(id).and_then(|one| one.parent.as_ref());
        }
        cleared.extend(path);
    }
    None
}
