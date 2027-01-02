//! A restore is complete when every component the backup named came back.

use std::collections::BTreeSet;

use crate::container::integrity::completeness;

pub fn complete(named: &BTreeSet<String>, restored: &BTreeSet<String>) -> bool {
    completeness::complete(named, restored)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_missing_component_leaves_it_incomplete() {
        let named: BTreeSet<String> = ["ledger".into(), "documents".into()].into();
        assert!(!complete(&named, &["ledger".to_string()].into()));
    }
}
