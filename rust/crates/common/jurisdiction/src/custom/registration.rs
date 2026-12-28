//! Adding a business's own places to a register.

use vimbai_common::validation::WorkBudget;

use crate::definition::JurisdictionDefinition;
use crate::registry::JurisdictionRegistry;
use crate::relationships::{Relationship, RelationshipKind};
use crate::JurisdictionError;

/// A register with a business's own places and what they hold. Every new place must be in a namespace a business keeps, every new
/// relationship must start at one of them, and none may change a public place, so a sales region can hold countries but no business
/// can rename, move or remove a country. The register given is left as it was.
pub fn register_own_places(
    base: &JurisdictionRegistry,
    edition: &str,
    places: Vec<JurisdictionDefinition>,
    relationships: Vec<Relationship>,
    budget: &mut WorkBudget,
) -> Result<JurisdictionRegistry, JurisdictionError> {
    for one in &places {
        if one.jurisdiction().namespace().can_hold_public_authority() {
            return Err(JurisdictionError::Definition(format!(
                "{} is a public place; a business adds only places of its own",
                one.jurisdiction()
            )));
        }
    }
    for one in &relationships {
        let own =
            |id: &crate::identity::JurisdictionId| !id.namespace().can_hold_public_authority();
        let allowed = matches!(
            one.kind(),
            RelationshipKind::Contains
                | RelationshipKind::Overlaps
                | RelationshipKind::AssociatedWith
        );
        if !own(one.from()) || !allowed {
            return Err(JurisdictionError::Definition(format!(
                "a business's own place may contain, overlap or be associated with a place, and {} {} {} is not that",
                one.from(),
                one.kind(),
                one.to()
            )));
        }
    }
    base.with(edition, places, relationships, budget)
}

#[cfg(test)]
mod tests {
    use vimbai_common::validation::WorkCost;

    use super::*;
    use crate::countries::place_of_code;
    use crate::definition::{JurisdictionKind, JurisdictionName};
    use crate::identity::{JurisdictionDefinitionId, JurisdictionId};
    use crate::provenance::SourceReference;
    use crate::registry::bundled;
    use crate::relationships::holders;
    use crate::temporal::{EffectivePeriod, TemporalQuery};
    use crate::tests::day;

    fn region() -> JurisdictionDefinition {
        let id = JurisdictionId::read("organisation/southern-sales").expect("an identity");
        JurisdictionDefinition::new(
            JurisdictionDefinitionId::new(id, 1).expect("a revision"),
            JurisdictionKind::Organisational,
            EffectivePeriod::ALWAYS,
            SourceReference::new("the business's own note").expect("a source"),
        )
        .and_then(|one| {
            one.named(JurisdictionName::new(
                "en",
                "Southern sales",
                EffectivePeriod::ALWAYS,
            )?)
        })
        .expect("a region")
    }

    fn holds(code: &str) -> Relationship {
        Relationship::new(
            JurisdictionId::read("organisation/southern-sales").expect("an identity"),
            RelationshipKind::Contains,
            place_of_code(code).expect("a place"),
            EffectivePeriod::ALWAYS,
            SourceReference::new("the business's own note").expect("a source"),
        )
        .expect("a relationship")
    }

    #[test]
    fn a_sales_region_holds_countries_and_changes_none_of_them() {
        let mut budget = WorkBudget::new(WorkCost::work(10_000_000));
        let before = bundled().snapshot_id().clone();
        let register = register_own_places(
            bundled(),
            "book-1",
            vec![region()],
            vec![holds("ZW"), holds("ZA")],
            &mut budget,
        )
        .expect("a register");
        let zimbabwe = place_of_code("ZW").expect("a place");
        let found = holders(
            register.relationships(),
            &zimbabwe,
            TemporalQuery::on(day("2026-12-28")),
            &mut budget,
        )
        .expect("holders");
        assert_eq!(
            found
                .iter()
                .map(|one| one.holder.to_string())
                .collect::<Vec<_>>(),
            ["organisation/southern-sales"]
        );
        assert_eq!(bundled().snapshot_id(), &before);

        let public_upward = Relationship::new(
            place_of_code("ZW").expect("a place"),
            RelationshipKind::MemberOf,
            JurisdictionId::read("organisation/southern-sales").expect("an identity"),
            EffectivePeriod::ALWAYS,
            SourceReference::new("wrong").expect("a source"),
        )
        .expect("a relationship");
        assert!(register_own_places(
            bundled(),
            "book-1",
            vec![region()],
            vec![public_upward],
            &mut budget
        )
        .is_err());
        let country = crate::countries::english_name("ZW")
            .map(|_| bundled().revisions(&zimbabwe).expect("known")[0].clone());
        assert!(register_own_places(
            bundled(),
            "book-1",
            country.into_iter().collect(),
            vec![],
            &mut budget
        )
        .is_err());
    }
}
