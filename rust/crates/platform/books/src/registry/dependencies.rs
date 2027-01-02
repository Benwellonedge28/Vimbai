//! A component of a Book's snapshot that depends on another is shown as verified only when the one it depends on has
//! the evidence too.

use std::collections::BTreeMap;

/// How a component stands in a snapshot.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Standing {
    Verified,
    /// Present, but the evidence for it (or for something it depends on) is missing.
    Unverified,
}

/// The standing of each component: verified when its own evidence is there and every component it depends on is
/// verified too. A dependency missing from the snapshot leaves the dependant unverified.
pub fn standings(
    evidence: &BTreeMap<String, bool>,
    depends_on: &BTreeMap<String, Vec<String>>,
) -> BTreeMap<String, Standing> {
    fn verified(
        name: &str,
        evidence: &BTreeMap<String, bool>,
        depends_on: &BTreeMap<String, Vec<String>>,
        seen: &mut Vec<String>,
    ) -> bool {
        if seen.iter().any(|one| one == name) {
            return false; // a loop proves nothing
        }
        if !evidence.get(name).copied().unwrap_or(false) {
            return false;
        }
        seen.push(name.to_owned());
        let ok = depends_on
            .get(name)
            .map(|needs| {
                needs
                    .iter()
                    .all(|one| verified(one, evidence, depends_on, seen))
            })
            .unwrap_or(true);
        seen.pop();
        ok
    }
    evidence
        .keys()
        .map(|name| {
            let standing = if verified(name, evidence, depends_on, &mut Vec::new()) {
                Standing::Verified
            } else {
                Standing::Unverified
            };
            (name.clone(), standing)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_component_is_verified_only_with_what_it_depends_on() {
        let evidence: BTreeMap<String, bool> = [
            ("ledger".into(), false),
            ("reports".into(), true),
            ("settings".into(), true),
        ]
        .into();
        let depends: BTreeMap<String, Vec<String>> =
            [("reports".into(), vec!["ledger".into()])].into();
        let found = standings(&evidence, &depends);
        assert_eq!(found["reports"], Standing::Unverified);
        assert_eq!(found["settings"], Standing::Verified);
        let looped: BTreeMap<String, Vec<String>> = [
            ("a".into(), vec!["b".into()]),
            ("b".into(), vec!["a".into()]),
        ]
        .into();
        let both: BTreeMap<String, bool> = [("a".into(), true), ("b".into(), true)].into();
        assert_eq!(standings(&both, &looped)["a"], Standing::Unverified);
    }
}
