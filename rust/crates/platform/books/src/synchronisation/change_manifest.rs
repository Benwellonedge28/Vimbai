//! A manifest of changes since a checkpoint: how many per component, and the sequence range covered.

use std::collections::BTreeMap;

use serde_json::{json, Value};

use super::component_changes::Change;

pub fn manifest(changes: &[Change], after: i64, through: i64) -> Value {
    let mut counts: BTreeMap<&str, usize> = BTreeMap::new();
    for change in changes
        .iter()
        .filter(|one| one.sequence > after && one.sequence <= through)
    {
        *counts.entry(change.component.as_str()).or_default() += 1;
    }
    json!({"after": after, "through": through, "components": counts})
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_manifest_counts_per_component() {
        let changes = [
            Change {
                component: "ledger".into(),
                sequence: 4,
                operation: "a".into(),
            },
            Change {
                component: "documents".into(),
                sequence: 5,
                operation: "b".into(),
            },
        ];
        let made = manifest(&changes, 3, 5);
        assert_eq!(made["components"]["ledger"], json!(1));
    }
}
