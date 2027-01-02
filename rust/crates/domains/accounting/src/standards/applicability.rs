//! Applicability: the approved edition is found from the exact jurisdiction, entity class, reporting purpose and cutoff.
//! A scope is "not applicable" only when an approved rule says so; anything else unresolved asks for configuration.
//! Once an edition is pinned to a decision, a later activation never changes that decision's replay.

use super::framework::Edition;
use super::registry::EditionRegistry;

#[derive(Debug, PartialEq, Eq)]
pub enum Applicability<'a> {
    Edition(&'a Edition),
    NotApplicable { rule: String },
    PendingConfiguration,
    Ambiguous(Vec<String>),
}

pub struct ExclusionRule {
    pub id: String,
    pub jurisdiction: String,
    pub entity_class: String,
}

pub fn resolve<'a>(
    registry: &'a EditionRegistry,
    exclusions: &[ExclusionRule],
    jurisdiction: &str,
    entity_class: &str,
    purpose: &str,
    on: &str,
) -> Applicability<'a> {
    if let Some(rule) = exclusions
        .iter()
        .find(|rule| rule.jurisdiction == jurisdiction && rule.entity_class == entity_class)
    {
        return Applicability::NotApplicable {
            rule: rule.id.clone(),
        };
    }
    let matching: Vec<&Edition> = registry
        .usable()
        .filter(|edition| edition.covers(jurisdiction, entity_class, purpose, on))
        .collect();
    match matching.as_slice() {
        [] => Applicability::PendingConfiguration,
        [one] => Applicability::Edition(one),
        many => Applicability::Ambiguous(
            many.iter()
                .map(|edition| format!("{} {}", edition.framework, edition.edition))
                .collect(),
        ),
    }
}

/// Replay a decision under the edition it was made with, whatever is active now.
pub fn replay<'a>(registry: &'a EditionRegistry, pinned: (&str, &str)) -> Option<&'a Edition> {
    registry.get(pinned.0, pinned.1)
}

#[cfg(test)]
mod tests {
    use super::super::framework::edition;
    use super::*;

    #[test]
    fn a_known_label_without_an_approved_edition_asks_for_configuration() {
        let mut registry = EditionRegistry::default();
        registry
            .admit(
                super::super::framework::Edition {
                    approved: false,
                    ..edition("ifrs", "2026")
                },
                "IASB",
            )
            .unwrap();
        assert_eq!(
            resolve(&registry, &[], "ZW", "company", "general", "2027-01-31"),
            Applicability::PendingConfiguration
        );
        registry.admit(edition("ifrs", "2027"), "IASB").unwrap();
        assert!(
            matches!(resolve(&registry, &[], "ZW", "company", "general", "2027-01-31"), Applicability::Edition(found) if found.edition == "2027")
        );
        assert!(replay(&registry, ("ifrs", "2026")).is_some());
        let exclusions = [ExclusionRule {
            id: "micro-exempt".into(),
            jurisdiction: "ZW".into(),
            entity_class: "company".into(),
        }];
        assert!(matches!(
            resolve(
                &registry,
                &exclusions,
                "ZW",
                "company",
                "general",
                "2027-01-31"
            ),
            Applicability::NotApplicable { .. }
        ));
    }
}
