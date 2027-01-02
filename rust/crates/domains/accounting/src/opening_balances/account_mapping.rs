//! Mapping legacy accounts: each legacy id maps to one scoped chart id. Two legacy ids landing on one account without
//! approval, or a legacy id with no mapping, are blockers kept in view.

use std::collections::BTreeMap;

pub fn blockers(
    legacy: &[&str],
    mapping: &BTreeMap<&str, &str>,
    approved_merges: &[&str],
) -> Vec<String> {
    let mut problems = Vec::new();
    let mut seen: BTreeMap<&str, &str> = BTreeMap::new();
    for id in legacy {
        match mapping.get(id) {
            None => problems.push(format!("{id} has no mapping")),
            Some(target) => {
                if let Some(first) = seen.insert(target, id) {
                    if !approved_merges.contains(target) {
                        problems.push(format!("{first} and {id} both map to {target}"));
                    }
                }
            }
        }
    }
    problems
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn collisions_and_gaps_block() {
        let mapping = BTreeMap::from([("L1", "acc-1"), ("L2", "acc-1")]);
        assert_eq!(
            blockers(&["L1", "L2", "L3"], &mapping, &[]),
            vec![
                "L1 and L2 both map to acc-1".to_string(),
                "L3 has no mapping".to_string()
            ]
        );
        assert_eq!(blockers(&["L1", "L2"], &mapping, &["acc-1"]).len(), 0);
    }
}
