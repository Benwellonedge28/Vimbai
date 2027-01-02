//! What differs between two named snapshots: added, changed and removed records. Removals are described, not applied.

use std::collections::BTreeMap;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Difference {
    pub added: Vec<String>,
    pub changed: Vec<String>,
    pub removed: Vec<String>,
}

pub fn between(base: &BTreeMap<String, String>, target: &BTreeMap<String, String>) -> Difference {
    let mut difference = Difference::default();
    for (id, digest) in target {
        match base.get(id) {
            None => difference.added.push(id.clone()),
            Some(old) if old != digest => difference.changed.push(id.clone()),
            Some(_) => {}
        }
    }
    difference.removed = base
        .keys()
        .filter(|id| !target.contains_key(*id))
        .cloned()
        .collect();
    difference
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn removals_are_listed_not_applied() {
        let base: BTreeMap<String, String> =
            [("a".into(), "1".into()), ("b".into(), "2".into())].into();
        let target: BTreeMap<String, String> =
            [("a".into(), "9".into()), ("c".into(), "3".into())].into();
        let difference = between(&base, &target);
        assert_eq!(difference.added, ["c"]);
        assert_eq!(difference.changed, ["a"]);
        assert_eq!(difference.removed, ["b"]);
        assert_eq!(base.len(), 2);
    }
}
