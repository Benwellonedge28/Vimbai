//! Treatment packages (TREATMENT-EXTENSION-CONTRACT): versioned, declarative treatments with an applicability
//! predicate, the evidence they need, a precedence, an optional calculation capability, posting semantics and disclosure
//! effects. Ambiguous matches, unauthorised packages and incompatible versions are refused. A treatment cannot post by
//! itself or skip authorisation; it only describes what the engine should propose. Versions are pinned for replay, and
//! retiring one keeps its history.

use std::collections::{BTreeMap, BTreeSet};

use crate::facts::business_fact::BusinessFact;

/// The treatment contract version this engine reads.
pub const CONTRACT_VERSION: u32 = 1;

/// When a treatment applies: a fact's semantic kind, an optional scope prefix, quantities it must carry and attributes
/// it must state (read from the fact's `attributes` extension).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Predicate {
    pub fact_kind: String,
    pub scope_prefix: Option<String>,
    pub requires_quantities: Vec<String>,
    pub attributes: Vec<(String, String)>,
    /// Evidence kinds whose presence makes the treatment apply, distinguishing it from a sibling for the same kind.
    pub when_evidence: Vec<String>,
    /// Evidence kinds whose presence makes the treatment not apply.
    pub unless_evidence: Vec<String>,
}

impl Predicate {
    pub fn matches(&self, fact: &BusinessFact) -> bool {
        fact.kind.name() == self.fact_kind
            && self
                .scope_prefix
                .as_deref()
                .is_none_or(|prefix| fact.scope.starts_with(prefix))
            && self
                .requires_quantities
                .iter()
                .all(|name| fact.quantity(name).is_some())
            && self
                .attributes
                .iter()
                .all(|(key, value)| attribute(fact, key) == Some(value.as_str()))
            && self
                .when_evidence
                .iter()
                .all(|kind| has_evidence(fact, kind))
            && !self
                .unless_evidence
                .iter()
                .any(|kind| has_evidence(fact, kind))
    }
}

pub fn attribute<'a>(fact: &'a BusinessFact, key: &str) -> Option<&'a str> {
    fact.extensions
        .get("attributes")
        .and_then(|all| all.get(key))
        .and_then(|value| value.as_str())
}

pub fn has_evidence(fact: &BusinessFact, kind: &str) -> bool {
    fact.evidence
        .iter()
        .any(|held| held.split(':').next() == Some(kind))
}

/// One proposed effect: an amount taken from a named quantity, moved from one class to another.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PostingRule {
    pub quantity: String,
    pub debit: String,
    pub credit: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Treatment {
    pub id: String,
    pub version: u32,
    pub package: String,
    pub contract_version: u32,
    pub applies: Predicate,
    pub evidence: Vec<String>,
    pub precedence: u32,
    pub calculation: Option<String>,
    pub postings: Vec<PostingRule>,
    pub disclosures: Vec<String>,
    /// A quantity that must equal the sum of every posted amount, such as a transaction price split across parts.
    pub reconciles_to: Option<String>,
    /// Pairs (quantity, ceiling): the first may not exceed the second.
    pub ceilings: Vec<(String, String)>,
    /// Dimension keys whose values every effect carries forward, such as a donor restriction.
    pub carries: Vec<String>,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Selection<'a> {
    One(&'a Treatment),
    None,
    Ambiguous(Vec<String>),
}

#[derive(Default)]
pub struct Registry {
    treatments: BTreeMap<(String, u32), Treatment>,
    retired: BTreeSet<(String, u32)>,
    authorised_packages: BTreeSet<String>,
}

impl Registry {
    pub fn authorise_package(&mut self, package: &str) {
        self.authorised_packages.insert(package.to_owned());
    }

    pub fn register(&mut self, treatment: Treatment) -> Result<(), String> {
        if !self.authorised_packages.contains(&treatment.package) {
            return Err(format!(
                "Package {} is not authorised to add treatments.",
                treatment.package
            ));
        }
        if treatment.contract_version != CONTRACT_VERSION {
            return Err(format!("{} is written for treatment contract {}, and this engine reads {CONTRACT_VERSION}.", treatment.id, treatment.contract_version));
        }
        let key = (treatment.id.clone(), treatment.version);
        if self.treatments.contains_key(&key) {
            return Err(format!(
                "{} version {} is already registered; a change is a new version.",
                treatment.id, treatment.version
            ));
        }
        for rule in &treatment.postings {
            if rule.debit == rule.credit {
                return Err(format!(
                    "{} moves {} from a class to itself.",
                    treatment.id, rule.quantity
                ));
            }
        }
        self.treatments.insert(key, treatment);
        Ok(())
    }

    /// Retire a version: it is no longer chosen, but a pinned replay still finds it.
    pub fn retire(&mut self, id: &str, version: u32) -> Result<(), String> {
        let key = (id.to_owned(), version);
        if !self.treatments.contains_key(&key) {
            return Err(format!("{id} version {version} is not registered."));
        }
        self.retired.insert(key);
        Ok(())
    }

    pub fn pinned(&self, id: &str, version: u32) -> Option<&Treatment> {
        self.treatments.get(&(id.to_owned(), version))
    }

    /// Choose the treatment for a fact: the latest active version of each treatment that applies, then the highest
    /// precedence. Two at the same precedence is ambiguous and chooses nothing.
    pub fn select(&self, fact: &BusinessFact) -> Selection<'_> {
        let mut latest: BTreeMap<&str, &Treatment> = BTreeMap::new();
        for (key, treatment) in &self.treatments {
            if self.retired.contains(key) || !treatment.applies.matches(fact) {
                continue;
            }
            let slot = latest.entry(treatment.id.as_str()).or_insert(treatment);
            if treatment.version > slot.version {
                *slot = treatment;
            }
        }
        let Some(top) = latest.values().map(|treatment| treatment.precedence).max() else {
            return Selection::None;
        };
        let best: Vec<&Treatment> = latest
            .values()
            .copied()
            .filter(|treatment| treatment.precedence == top)
            .collect();
        match best.as_slice() {
            [one] => Selection::One(one),
            many => Selection::Ambiguous(
                many.iter()
                    .map(|treatment| format!("{} v{}", treatment.id, treatment.version))
                    .collect(),
            ),
        }
    }

    pub fn active(&self) -> impl Iterator<Item = &Treatment> {
        self.treatments
            .iter()
            .filter(|(key, _)| !self.retired.contains(key))
            .map(|(_, treatment)| treatment)
    }
}

#[cfg(test)]
pub(crate) fn treatment(id: &str, kind: &str) -> Treatment {
    Treatment {
        id: id.into(),
        version: 1,
        package: "pkg".into(),
        contract_version: CONTRACT_VERSION,
        applies: Predicate {
            fact_kind: kind.into(),
            ..Predicate::default()
        },
        evidence: vec![],
        precedence: 1,
        calculation: None,
        postings: vec![PostingRule {
            quantity: "consideration".into(),
            debit: "receivable".into(),
            credit: "revenue".into(),
        }],
        disclosures: vec![],
        reconciles_to: None,
        ceilings: vec![],
        carries: vec![],
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::facts::business_fact::sample;
    use crate::facts::types::FactKind;

    fn registry() -> Registry {
        let mut registry = Registry::default();
        registry.authorise_package("pkg");
        registry
    }

    #[test]
    fn unauthorised_and_incompatible_packages_are_refused() {
        let mut registry = registry();
        let mut other = treatment("t", "sale");
        other.package = "stranger".into();
        assert!(registry.register(other).is_err());
        let mut old = treatment("t", "sale");
        old.contract_version = 0;
        assert!(registry.register(old).is_err());
        registry.register(treatment("t", "sale")).unwrap();
        assert!(registry.register(treatment("t", "sale")).is_err());
    }

    #[test]
    fn ambiguity_chooses_nothing_and_precedence_breaks_it() {
        let mut registry = registry();
        registry.register(treatment("a", "sale")).unwrap();
        registry.register(treatment("b", "sale")).unwrap();
        assert!(
            matches!(registry.select(&sample(FactKind::Sale)), Selection::Ambiguous(names) if names.len() == 2)
        );
        let mut c = treatment("c", "sale");
        c.precedence = 5;
        registry.register(c).unwrap();
        assert!(
            matches!(registry.select(&sample(FactKind::Sale)), Selection::One(chosen) if chosen.id == "c")
        );
        assert_eq!(
            registry.select(&sample(FactKind::Purchase)),
            Selection::None
        );
    }

    #[test]
    fn retiring_keeps_a_pinned_version() {
        let mut registry = registry();
        registry.register(treatment("t", "sale")).unwrap();
        let mut second = treatment("t", "sale");
        second.version = 2;
        registry.register(second).unwrap();
        assert!(
            matches!(registry.select(&sample(FactKind::Sale)), Selection::One(chosen) if chosen.version == 2)
        );
        registry.retire("t", 2).unwrap();
        assert!(
            matches!(registry.select(&sample(FactKind::Sale)), Selection::One(chosen) if chosen.version == 1)
        );
        assert!(registry.pinned("t", 2).is_some());
    }

    #[test]
    fn attributes_and_evidence_narrow_a_predicate() {
        let mut fact = sample(FactKind::Sale);
        fact.extensions = serde_json::json!({"attributes": {"use": "investment"}});
        fact.evidence.push("delivery:9".into());
        let predicate = Predicate {
            fact_kind: "sale".into(),
            attributes: vec![("use".into(), "investment".into())],
            when_evidence: vec!["delivery".into()],
            ..Predicate::default()
        };
        assert!(predicate.matches(&fact));
        let unless = Predicate {
            unless_evidence: vec!["delivery".into()],
            ..predicate.clone()
        };
        assert!(!unless.matches(&fact));
    }
}
