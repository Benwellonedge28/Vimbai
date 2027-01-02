//! Conflicts: when two admitted rules collide on the same Book, purpose, priority and cutoff, the answer names both rules
//! and the collision. Settling it needs a versioned resolution and a fresh evidence cut.

use super::registry::PrincipleRule;
use super::Qualification;

pub fn find(rules: &[&PrincipleRule], cutoff: &str) -> Option<Qualification> {
    let live: Vec<&&PrincipleRule> = rules.iter().filter(|rule| rule.covers(cutoff)).collect();
    let mut ids = Vec::new();
    for (index, a) in live.iter().enumerate() {
        for b in live.iter().skip(index + 1) {
            if a.book == b.book
                && a.purpose == b.purpose
                && a.priority == b.priority
                && a.id != b.id
            {
                ids.push(a.id.clone());
                ids.push(b.id.clone());
            }
        }
    }
    ids.sort();
    ids.dedup();
    (!ids.is_empty()).then_some(Qualification::Conflict(ids))
}

/// A resolution settles a conflict only at a newer evidence cut than the one the conflict was found at.
pub fn resolve(
    conflict_cut: &str,
    resolution_version: u32,
    resolution_cut: &str,
) -> Result<(), String> {
    if resolution_version == 0 {
        return Err("A resolution is versioned.".into());
    }
    if resolution_cut <= conflict_cut {
        return Err("A resolution needs a fresh evidence cut.".into());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::super::registry::rule;
    use super::*;

    #[test]
    fn both_rules_are_named_in_any_order() {
        let (a, b) = (rule("a", 1), rule("b", 1));
        assert_eq!(find(&[&a, &b], "2027-01-02"), find(&[&b, &a], "2027-01-02"));
        assert_eq!(
            find(&[&a, &b], "2027-01-02"),
            Some(Qualification::Conflict(vec!["a".into(), "b".into()]))
        );
        assert!(resolve("2027-01-02", 1, "2027-01-02").is_err());
        assert!(resolve("2027-01-02", 1, "2027-01-03").is_ok());
    }
}
