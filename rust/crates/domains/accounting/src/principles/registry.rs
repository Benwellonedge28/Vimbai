//! The principle registry: rule identifiers and versions never change once published. A new version is published only
//! when its effective coverage is unique and it is approved; old versions stay for replay.

use std::collections::BTreeMap;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PrincipleRule {
    pub id: String,
    pub version: u32,
    pub purpose: String,
    pub book: String,
    pub basis: String,
    pub from: String,
    pub until: Option<String>,
    pub priority: u32,
    pub approved: bool,
}

impl PrincipleRule {
    pub fn covers(&self, day: &str) -> bool {
        self.from.as_str() <= day && self.until.as_deref().is_none_or(|until| day < until)
    }

    fn overlaps(&self, other: &PrincipleRule) -> bool {
        let starts_before_other_ends = other
            .until
            .as_deref()
            .is_none_or(|until| self.from.as_str() < until);
        let other_starts_before_self_ends = self
            .until
            .as_deref()
            .is_none_or(|until| other.from.as_str() < until);
        self.purpose == other.purpose
            && self.book == other.book
            && self.basis == other.basis
            && starts_before_other_ends
            && other_starts_before_self_ends
    }
}

#[derive(Default)]
pub struct PrincipleRegistry {
    pub rules: BTreeMap<(String, u32), PrincipleRule>,
}

impl PrincipleRegistry {
    pub fn publish(&mut self, rule: PrincipleRule) -> Result<(), String> {
        if !rule.approved {
            return Err(format!("{} v{} is not approved.", rule.id, rule.version));
        }
        if self.rules.contains_key(&(rule.id.clone(), rule.version)) {
            return Err(format!(
                "{} v{} is already published and does not change.",
                rule.id, rule.version
            ));
        }
        if let Some(clash) = self.rules.values().find(|held| {
            held.id != rule.id && held.priority == rule.priority && held.overlaps(&rule)
        }) {
            return Err(format!(
                "{} v{} covers the same ground as {} v{}.",
                rule.id, rule.version, clash.id, clash.version
            ));
        }
        self.rules.insert((rule.id.clone(), rule.version), rule);
        Ok(())
    }

    pub fn version(&self, id: &str, version: u32) -> Option<&PrincipleRule> {
        self.rules.get(&(id.to_owned(), version))
    }
}

#[cfg(test)]
pub(crate) fn rule(id: &str, priority: u32) -> PrincipleRule {
    PrincipleRule {
        id: id.into(),
        version: 1,
        purpose: "statutory".into(),
        book: "book-b".into(),
        basis: "accrual".into(),
        from: "2026-01-01".into(),
        until: None,
        priority,
        approved: true,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn versions_are_immutable_and_coverage_unique() {
        let mut registry = PrincipleRegistry::default();
        registry.publish(rule("a", 1)).unwrap();
        assert!(registry.publish(rule("a", 1)).is_err());
        assert!(registry.publish(rule("b", 1)).is_err());
        registry
            .publish(PrincipleRule {
                version: 2,
                ..rule("a", 1)
            })
            .unwrap();
        assert!(registry.version("a", 1).is_some());
        assert!(registry
            .publish(PrincipleRule {
                approved: false,
                ..rule("c", 2)
            })
            .is_err());
    }
}
