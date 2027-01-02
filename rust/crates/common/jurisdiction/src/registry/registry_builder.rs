//! Putting a register together, and refusing one whose parts disagree.

use std::collections::BTreeMap;

use vimbai_common::validation::{WorkBudget, WorkCost};

use super::{snapshots::digest_of, JurisdictionRegistry};
use crate::authorities::{AuthorityDefinition, AuthoritySuccession};
use crate::definition::JurisdictionDefinition;
use crate::identity::{AuthorityId, CodeScheme, JurisdictionId};
use crate::recognition::RecognitionClaim;
use crate::relationships::{check_graph, Relationship, RelationshipKind};
use crate::JurisdictionError;

#[derive(Clone, Debug, Default)]
pub struct RegistryBuilder {
    edition: String,
    definitions: Vec<JurisdictionDefinition>,
    relationships: Vec<Relationship>,
    authorities: Vec<AuthorityDefinition>,
    successions: Vec<AuthoritySuccession>,
    claims: Vec<RecognitionClaim>,
}

impl RegistryBuilder {
    /// The name of the edition, such as `vimbai-2026-12-28`. A question that names another edition is told it is not here.
    pub fn new(edition: &str) -> Self {
        Self {
            edition: edition.trim().to_owned(),
            ..Self::default()
        }
    }

    #[must_use]
    pub fn place(mut self, definition: JurisdictionDefinition) -> Self {
        self.definitions.push(definition);
        self
    }

    #[must_use]
    pub fn relationship(mut self, relationship: Relationship) -> Self {
        self.relationships.push(relationship);
        self
    }

    #[must_use]
    pub fn authority(mut self, authority: AuthorityDefinition) -> Self {
        self.authorities.push(authority);
        self
    }

    #[must_use]
    pub fn succession(mut self, succession: AuthoritySuccession) -> Self {
        self.successions.push(succession);
        self
    }

    #[must_use]
    pub fn claim(mut self, claim: RecognitionClaim) -> Self {
        self.claims.push(claim);
        self
    }

    /// Checks everything together. A register that fails is not made, so whoever held the last one still holds it unchanged.
    pub fn build(self, budget: &mut WorkBudget) -> Result<JurisdictionRegistry, JurisdictionError> {
        let Self {
            edition,
            mut definitions,
            mut relationships,
            mut authorities,
            mut successions,
            mut claims,
        } = self;
        if edition.is_empty() || edition.len() > 64 || edition.chars().any(char::is_control) {
            return Err(JurisdictionError::unreadable(
                "the edition of a register",
                &edition,
            ));
        }
        budget.charge_each(definitions.len() + relationships.len(), WorkCost::work(1))?;
        definitions.sort_by(|one, other| one.id().cmp(other.id()));
        same_revision_same_record(&mut definitions)?;
        let by_place = index_places(&definitions);
        revisions_agree(&definitions, &by_place, budget)?;
        let by_code = index_codes(&definitions, budget)?;
        relationships.sort();
        relationships.dedup();
        for one in &relationships {
            for end in [one.from(), one.to()] {
                if !by_place.contains_key(end) {
                    return Err(JurisdictionError::Unknown(end.to_string()));
                }
            }
            let speaks_for_the_public = matches!(
                one.kind(),
                RelationshipKind::Administers
                    | RelationshipKind::DelegatesTo
                    | RelationshipKind::Recognises
                    | RelationshipKind::Claims
            );
            if speaks_for_the_public && !one.from().namespace().can_hold_public_authority() {
                return Err(JurisdictionError::Definition(format!(
                    "{} is a place a business keeps for itself, so it cannot be one that {} another",
                    one.from(),
                    one.kind()
                )));
            }
        }
        check_graph(&relationships, budget)?;
        check_authorities(
            &mut authorities,
            &mut successions,
            &by_place,
            &definitions,
            budget,
        )?;
        claims.sort();
        claims.dedup();
        for one in &claims {
            for end in [one.claimant(), one.subject()] {
                if !by_place.contains_key(end) {
                    return Err(JurisdictionError::Unknown(end.to_string()));
                }
            }
        }
        let snapshot = digest_of(
            &edition,
            &definitions,
            &relationships,
            &authorities,
            &successions,
            &claims,
        );
        Ok(JurisdictionRegistry {
            edition,
            definitions,
            relationships,
            authorities,
            successions,
            claims,
            by_place,
            by_code,
            snapshot,
        })
    }
}

/// Each authority works for a place of the register on days the place existed; two records of one authority known together speak of
/// different days; a succession joins two authorities of the register and nobody takes over from itself through others.
fn check_authorities(
    authorities: &mut Vec<AuthorityDefinition>,
    successions: &mut Vec<AuthoritySuccession>,
    by_place: &BTreeMap<JurisdictionId, Vec<usize>>,
    definitions: &[JurisdictionDefinition],
    budget: &mut WorkBudget,
) -> Result<(), JurisdictionError> {
    authorities
        .sort_by(|one, other| (one.id(), one.existence()).cmp(&(other.id(), other.existence())));
    authorities.dedup();
    for (at, one) in authorities.iter().enumerate() {
        budget.charge(WorkCost::work(1))?;
        let revisions = by_place
            .get(one.place())
            .ok_or_else(|| JurisdictionError::Unknown(one.place().to_string()))?;
        if !revisions
            .iter()
            .any(|&revision| definitions[revision].existence().overlaps(one.existence()))
        {
            return Err(JurisdictionError::Definition(format!(
                "{} works for {} on days when that place did not exist",
                one.id(),
                one.place()
            )));
        }
        for other in &authorities[at + 1..] {
            budget.charge(WorkCost::work(1))?;
            let together = one
                .known_period()
                .as_period()
                .overlaps(other.known_period().as_period());
            if other.id() == one.id() && together && one.existence().overlaps(other.existence()) {
                return Err(JurisdictionError::Conflict(format!(
                    "{} is written down twice for the same days",
                    one.id()
                )));
            }
        }
    }
    successions.sort();
    successions.dedup();
    let known: Vec<&AuthorityId> = authorities.iter().map(AuthorityDefinition::id).collect();
    let mut earlier: BTreeMap<&AuthorityId, Vec<&AuthorityId>> = BTreeMap::new();
    for one in successions.iter() {
        for end in [&one.later, &one.earlier] {
            if !known.contains(&end) {
                return Err(JurisdictionError::Unknown(end.to_string()));
            }
        }
        earlier.entry(&one.later).or_default().push(&one.earlier);
    }
    for &start in earlier.keys() {
        let mut seen = vec![start];
        let mut next: Vec<&AuthorityId> = earlier.get(start).cloned().unwrap_or_default();
        while let Some(one) = next.pop() {
            budget.charge(WorkCost::work(1))?;
            if one == start {
                return Err(JurisdictionError::Cycle(vec![
                    start.to_string(),
                    one.to_string(),
                ]));
            }
            if !seen.contains(&one) {
                seen.push(one);
                next.extend(earlier.get(one).cloned().unwrap_or_default());
            }
        }
    }
    Ok(())
}

/// The same revision given twice is kept once. The same revision with something different in it is refused.
fn same_revision_same_record(
    definitions: &mut Vec<JurisdictionDefinition>,
) -> Result<(), JurisdictionError> {
    for pair in definitions.windows(2) {
        if pair[0].id() == pair[1].id() && pair[0] != pair[1] {
            return Err(JurisdictionError::Conflict(format!(
                "{} is given twice, and the two say different things",
                pair[0].id()
            )));
        }
    }
    definitions.dedup();
    Ok(())
}

fn index_places(definitions: &[JurisdictionDefinition]) -> BTreeMap<JurisdictionId, Vec<usize>> {
    let mut by_place: BTreeMap<JurisdictionId, Vec<usize>> = BTreeMap::new();
    for (at, one) in definitions.iter().enumerate() {
        by_place
            .entry(one.jurisdiction().clone())
            .or_default()
            .push(at);
    }
    by_place
}

/// Two revisions of a place that were known at the same time must speak of different days, or a question would get two answers.
fn revisions_agree(
    definitions: &[JurisdictionDefinition],
    by_place: &BTreeMap<JurisdictionId, Vec<usize>>,
    budget: &mut WorkBudget,
) -> Result<(), JurisdictionError> {
    for (place, revisions) in by_place {
        for (index, &one) in revisions.iter().enumerate() {
            for &other in &revisions[index + 1..] {
                budget.charge(WorkCost::work(1))?;
                let (one, other) = (&definitions[one], &definitions[other]);
                let known_together = one
                    .known_period()
                    .as_period()
                    .overlaps(other.known_period().as_period());
                if known_together && one.existence().overlaps(other.existence()) {
                    return Err(JurisdictionError::Conflict(format!(
                        "{} and {} of {place} were known at the same time and speak of the same days",
                        one.id(),
                        other.id()
                    )));
                }
            }
        }
    }
    Ok(())
}

/// One list gives a code to one place at a time. The same code may go to another place on other days.
fn index_codes(
    definitions: &[JurisdictionDefinition],
    budget: &mut WorkBudget,
) -> Result<BTreeMap<String, Vec<(usize, usize)>>, JurisdictionError> {
    let mut by_code: BTreeMap<String, Vec<(usize, usize)>> = BTreeMap::new();
    for (at, one) in definitions.iter().enumerate() {
        for (held_at, held) in one.codes().iter().enumerate() {
            budget.charge(WorkCost::work(1))?;
            let same: &mut Vec<(usize, usize)> =
                by_code.entry(held.code.value().to_owned()).or_default();
            for &(other_at, other_held_at) in same.iter() {
                let other = &definitions[other_at];
                let other_held = &other.codes()[other_held_at];
                let same_list: bool = held.code.scheme() == other_held.code.scheme();
                let together = held.period.overlaps(other_held.period)
                    && one
                        .known_period()
                        .as_period()
                        .overlaps(other.known_period().as_period());
                if same_list && together && one.jurisdiction() != other.jurisdiction() {
                    return Err(JurisdictionError::Conflict(format!(
                        "{} is given to both {} and {} on the same days",
                        held.code,
                        other.jurisdiction(),
                        one.jurisdiction()
                    )));
                }
            }
            same.push((at, held_at));
        }
    }
    Ok(by_code)
}

impl JurisdictionRegistry {
    /// A new register with these additions, under a new edition. This one is left as it was, whether the new one is made or refused.
    pub fn with(
        &self,
        edition: &str,
        places: impl IntoIterator<Item = JurisdictionDefinition>,
        relationships: impl IntoIterator<Item = Relationship>,
        budget: &mut WorkBudget,
    ) -> Result<Self, JurisdictionError> {
        let mut builder = RegistryBuilder::new(edition);
        builder.definitions = self.definitions.iter().cloned().chain(places).collect();
        builder.relationships = self
            .relationships
            .iter()
            .cloned()
            .chain(relationships)
            .collect();
        builder.build(budget)
    }

    /// Whether any code of this register comes from this list, in this edition when one is named.
    pub fn has_scheme(&self, name: &str, edition: Option<&str>) -> bool {
        self.definitions
            .iter()
            .flat_map(|one| one.codes())
            .any(|held| {
                let scheme: &CodeScheme = held.code.scheme();
                scheme.name() == name
                    && edition.is_none_or(|edition| scheme.edition() == Some(edition))
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::countries::place_of_code;
    use crate::definition::{JurisdictionKind, JurisdictionName};
    use crate::identity::{ExternalIdentifier, JurisdictionDefinitionId};
    use crate::provenance::SourceReference;
    use crate::registry::bundled;
    use crate::temporal::EffectivePeriod;
    use crate::tests::day;

    fn budget() -> WorkBudget {
        WorkBudget::new(WorkCost::work(10_000_000))
    }

    fn region(key: &str, code: &str) -> JurisdictionDefinition {
        let id = JurisdictionId::read(&format!("test/{key}")).expect("an identity");
        JurisdictionDefinition::new(
            JurisdictionDefinitionId::new(id, 1).expect("a revision"),
            JurisdictionKind::Special,
            EffectivePeriod::ALWAYS,
            SourceReference::new("an overlay").expect("a source"),
        )
        .and_then(|one| one.named(JurisdictionName::new("en", key, EffectivePeriod::ALWAYS)?))
        .and_then(|one| {
            one.coded(
                ExternalIdentifier::new(CodeScheme::alpha2(), code)?,
                EffectivePeriod::ALWAYS,
            )
        })
        .expect("a region")
    }

    /// J4: a code given to a place that already has it is refused, and the register in use stays as it was.
    #[test]
    fn an_addition_that_disagrees_is_refused_and_leaves_the_register_as_it_was() {
        let before = bundled().snapshot_id().clone();
        let refused = bundled().with("overlay-1", [region("free-zone", "ZW")], [], &mut budget());
        assert!(matches!(refused, Err(JurisdictionError::Conflict(_))));
        let cycle = [
            Relationship::new(
                place_of_code("ZA").expect("a place"),
                RelationshipKind::Contains,
                place_of_code("ZW").expect("a place"),
                EffectivePeriod::ALWAYS,
                SourceReference::new("wrong").expect("a source"),
            )
            .expect("a relationship"),
            Relationship::new(
                place_of_code("ZW").expect("a place"),
                RelationshipKind::Contains,
                place_of_code("ZA").expect("a place"),
                EffectivePeriod::ALWAYS,
                SourceReference::new("wrong").expect("a source"),
            )
            .expect("a relationship"),
        ];
        assert!(matches!(
            bundled().with("overlay-2", [], cycle, &mut budget()),
            Err(JurisdictionError::Cycle(_))
        ));
        let unknown_end = Relationship::new(
            JurisdictionId::read("test/nowhere").expect("an identity"),
            RelationshipKind::MemberOf,
            place_of_code("ZW").expect("a place"),
            EffectivePeriod::ALWAYS,
            SourceReference::new("wrong").expect("a source"),
        )
        .expect("a relationship");
        assert!(matches!(
            bundled().with("overlay-3", [], [unknown_end], &mut budget()),
            Err(JurisdictionError::Unknown(_))
        ));
        assert_eq!(bundled().snapshot_id(), &before);

        let added = bundled()
            .with("overlay-4", [region("free-zone", "QZ")], [], &mut budget())
            .expect("a register");
        assert_ne!(added.snapshot_id(), &before);
        assert_eq!(added.edition(), "overlay-4");
    }

    #[test]
    fn the_same_revision_twice_is_kept_once_but_two_different_ones_are_refused() {
        let same = RegistryBuilder::new("test")
            .place(region("a", "QA"))
            .place(region("a", "QA"))
            .build(&mut budget());
        assert_eq!(same.expect("a register").definitions().len(), 1);
        let different = RegistryBuilder::new("test")
            .place(region("a", "QA"))
            .place(region("a", "QB"))
            .build(&mut budget());
        assert!(matches!(different, Err(JurisdictionError::Conflict(_))));
    }

    #[test]
    fn two_revisions_known_together_may_not_speak_of_the_same_days() {
        let first = region("a", "QA");
        let second = JurisdictionDefinition::new(
            JurisdictionDefinitionId::new(first.jurisdiction().clone(), 2).expect("a revision"),
            JurisdictionKind::Special,
            EffectivePeriod::new(Some(day("2026-01-01")), None).expect("a period"),
            SourceReference::new("a correction").expect("a source"),
        )
        .expect("a revision");
        let both = RegistryBuilder::new("test")
            .place(first.clone())
            .place(second.clone())
            .build(&mut budget());
        assert!(matches!(both, Err(JurisdictionError::Conflict(_))));
        let replaced = first.known(
            crate::temporal::KnownPeriod::new(None, Some(day("2026-02-01"))).expect("a period"),
        );
        let corrected = second.known(
            crate::temporal::KnownPeriod::new(Some(day("2026-02-01")), None).expect("a period"),
        );
        assert!(RegistryBuilder::new("test")
            .place(replaced)
            .place(corrected)
            .build(&mut budget())
            .is_ok());
    }

    #[test]
    fn authorities_work_for_places_of_the_register_on_their_days_and_none_takes_over_from_itself() {
        use crate::authorities::{AuthorityDefinition, AuthorityKind, AuthoritySuccession};
        use crate::definition::JurisdictionName;
        use crate::temporal::TemporalQuery;
        let source = || SourceReference::new("a test").expect("a source");
        let since = |text: &str| EffectivePeriod::new(Some(day(text)), None).expect("a period");
        let until = |text: &str| EffectivePeriod::new(None, Some(day(text))).expect("a period");
        let body = |key: &str, code: &str, period: EffectivePeriod| {
            AuthorityDefinition::new(
                crate::identity::AuthorityId::read(&format!("test/{key}")).expect("an identity"),
                place_of_code(code).expect("a place"),
                &[AuthorityKind::Revenue],
                period,
                source(),
            )
            .and_then(|one| one.named(JurisdictionName::new("en", key, period)?))
            .expect("an authority")
        };
        let follows = |later: &str, earlier: &str| {
            AuthoritySuccession::new(
                crate::identity::AuthorityId::read(&format!("test/{later}")).expect("an identity"),
                crate::identity::AuthorityId::read(&format!("test/{earlier}"))
                    .expect("an identity"),
                since("2001-01-01"),
                source(),
            )
            .expect("a succession")
        };
        let register = RegistryBuilder::new("test")
            .place(region("free-zone", "QZ"))
            .authority(body("old-tax-office", "ZW", until("2001-01-01")))
            .authority(body("revenue-authority", "ZW", since("2001-01-01")))
            .succession(follows("revenue-authority", "old-tax-office"))
            .build(&mut budget());
        assert!(
            matches!(register, Err(JurisdictionError::Unknown(_))),
            "Zimbabwe is not in this register"
        );

        let mut builder = RegistryBuilder::new("test");
        for one in crate::countries::every_country().expect("places") {
            builder = builder.place(one);
        }
        let register = builder
            .authority(body("old-tax-office", "ZW", until("2001-01-01")))
            .authority(body("revenue-authority", "ZW", since("2001-01-01")))
            .succession(follows("revenue-authority", "old-tax-office"))
            .build(&mut budget())
            .expect("a register");
        let zimbabwe = place_of_code("ZW").expect("a place");
        let on = |text: &str| TemporalQuery::on(day(text));
        let names = |text: &str| -> Vec<String> {
            register
                .authorities_of(&zimbabwe, Some(AuthorityKind::Revenue), on(text))
                .iter()
                .map(|one| one.id().to_string())
                .collect()
        };
        assert_eq!(names("1995-01-01"), ["test/old-tax-office"]);
        assert_eq!(names("2026-12-28"), ["test/revenue-authority"]);
        assert!(register
            .authorities_of(&zimbabwe, Some(AuthorityKind::Court), on("2026-12-28"))
            .is_empty());

        let before_the_country = body("colonial-office", "ZW", until("1970-01-01"));
        assert!(register.with("test-2", [], [], &mut budget()).is_ok());
        let mut again = RegistryBuilder::new("test");
        for one in register.definitions() {
            again = again.place(one.clone());
        }
        assert!(
            again
                .clone()
                .authority(before_the_country)
                .build(&mut budget())
                .is_err(),
            "Zimbabwe did not exist in 1969"
        );
        let both_ways = again
            .authority(body("a", "ZW", EffectivePeriod::ALWAYS))
            .authority(body("b", "ZA", EffectivePeriod::ALWAYS))
            .succession(follows("a", "b"))
            .succession(follows("b", "a"))
            .build(&mut budget());
        assert!(matches!(both_ways, Err(JurisdictionError::Cycle(_))));
    }
}
