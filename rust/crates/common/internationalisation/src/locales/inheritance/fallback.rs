//! The chain of fallbacks of a language.

use std::collections::BTreeMap;

use crate::locales::{LocaleDefinition, LocaleId};

/// The language and its fallbacks, nearest first. The register has refused loops, so the chain ends; a chain longer than the
/// register stops there all the same.
pub(crate) fn chain<'a>(
    held: &'a BTreeMap<LocaleId, LocaleDefinition>,
    start: &'a LocaleId,
) -> Vec<&'a LocaleId> {
    let mut found = vec![start];
    let mut at = start;
    while let Some(parent) = held.get(at).and_then(|one| one.parent.as_ref()) {
        if found.len() > held.len() || found.contains(&parent) {
            break;
        }
        found.push(parent);
        at = parent;
    }
    found
}
