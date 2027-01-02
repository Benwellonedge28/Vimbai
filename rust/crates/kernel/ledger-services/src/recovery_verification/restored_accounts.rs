//! The copy's chart holds every account the source's does, closed ones included.

use std::collections::BTreeSet;

pub fn missing(source: &BTreeSet<String>, restored: &BTreeSet<String>) -> Vec<String> {
    source.difference(restored).cloned().collect()
}
