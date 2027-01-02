//! A collection's manifest in a package: the records it should hold. A package without all of them is incomplete.

use std::collections::BTreeSet;

use crate::container::integrity::completeness;

pub fn complete(named: &BTreeSet<String>, packaged: &BTreeSet<String>) -> bool {
    completeness::complete(named, packaged)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_missing_record_leaves_it_incomplete() {
        let named: BTreeSet<String> = ["r1".into(), "r2".into()].into();
        assert!(!complete(&named, &["r1".to_string()].into()));
        assert!(complete(&named, &named));
    }
}
