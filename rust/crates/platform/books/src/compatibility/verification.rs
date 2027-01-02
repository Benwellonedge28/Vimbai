//! Checking a migration of older Books: the copy holds the same identities as the source, one for one. The same count
//! with different ids is blocked, and the report names what differs.

use std::collections::BTreeSet;

use serde_json::Value;

use super::record_mapping::{identity, Identity};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Report {
    pub missing: Vec<Identity>,
    pub unexpected: Vec<Identity>,
}

impl Report {
    pub fn passed(&self) -> bool {
        self.missing.is_empty() && self.unexpected.is_empty()
    }
}

pub fn compare(source: &[Value], copy: &[Value]) -> Report {
    let left: BTreeSet<Identity> = source.iter().map(identity).collect();
    let right: BTreeSet<Identity> = copy.iter().map(identity).collect();
    Report {
        missing: left.difference(&right).cloned().collect(),
        unexpected: right.difference(&left).cloned().collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn two_books_for_two_books_with_other_ids_is_blocked() {
        let source = [
            json!({"id": "a", "created_by": "u"}),
            json!({"id": "b", "created_by": "u"}),
        ];
        let copy = [
            json!({"id": "a", "created_by": "u"}),
            json!({"id": "c", "created_by": "u"}),
        ];
        let report = compare(&source, &copy);
        assert!(!report.passed());
        assert_eq!(report.missing[0].id, "b");
        assert_eq!(report.unexpected[0].id, "c");
        assert!(compare(&source, &source.clone()).passed());
    }
}
