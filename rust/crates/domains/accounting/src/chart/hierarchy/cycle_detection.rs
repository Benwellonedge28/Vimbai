//! Cycle detection: a proposed parent that would make an account its own ancestor, within the same chart revision, is
//! refused before the edit is published.

use std::collections::BTreeMap;

pub fn creates_cycle(parents: &BTreeMap<&str, &str>, child: &str, proposed_parent: &str) -> bool {
    let mut current = Some(proposed_parent);
    let mut steps = 0;
    while let Some(node) = current {
        if node == child {
            return true;
        }
        steps += 1;
        if steps > parents.len() + 1 {
            return true;
        }
        current = parents.get(node).copied();
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_parent_under_its_own_child_is_refused() {
        let parents = BTreeMap::from([("cash", "current"), ("current", "assets")]);
        assert!(creates_cycle(&parents, "assets", "cash"));
        assert!(!creates_cycle(&parents, "bank", "current"));
    }
}
