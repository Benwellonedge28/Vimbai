//! One authority, as known for a time.

use vimbai_common::temporal::CivilDate;

use super::AuthorityKind;
use crate::definition::JurisdictionName;
use crate::identity::{AuthorityId, JurisdictionId};
use crate::provenance::SourceReference;
use crate::temporal::{EffectivePeriod, KnownPeriod};
use crate::JurisdictionError;

/// What an authority is called, what it does, the place it works for, the days it existed and the laws that make it. A business's own
/// place cannot have one: writing down a place does not make a public body.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AuthorityDefinition {
    id: AuthorityId,
    place: JurisdictionId,
    kinds: Vec<AuthorityKind>,
    existence: EffectivePeriod,
    known: KnownPeriod,
    names: Vec<JurisdictionName>,
    mandate: Vec<SourceReference>,
    source: SourceReference,
}

impl AuthorityDefinition {
    pub fn new(
        id: AuthorityId,
        place: JurisdictionId,
        kinds: &[AuthorityKind],
        existence: EffectivePeriod,
        source: SourceReference,
    ) -> Result<Self, JurisdictionError> {
        if kinds.is_empty() {
            return Err(JurisdictionError::Definition(format!("say what {id} does")));
        }
        if !place.namespace().can_hold_public_authority()
            || !id.namespace().can_hold_public_authority()
        {
            return Err(JurisdictionError::Definition(format!(
                "{id} cannot be a public authority of {place}, which a business keeps for itself"
            )));
        }
        let mut kinds = kinds.to_vec();
        kinds.sort();
        kinds.dedup();
        Ok(Self {
            id,
            place,
            kinds,
            existence,
            known: KnownPeriod::ALWAYS,
            names: Vec::new(),
            mandate: Vec::new(),
            source,
        })
    }

    /// A name for some of the days it existed. Two names in one language may not be in use on the same day.
    pub fn named(mut self, name: JurisdictionName) -> Result<Self, JurisdictionError> {
        let clash = self.names.iter().any(|held| {
            held.language() == name.language() && held.period().overlaps(name.period())
        });
        if clash || !name.period().overlaps(self.existence) {
            return Err(JurisdictionError::Definition(format!(
                "{} cannot be called {:?} on those days",
                self.id,
                name.text()
            )));
        }
        self.names.push(name);
        self.names.sort();
        Ok(self)
    }

    /// A law or instrument that gives the authority its powers.
    #[must_use]
    pub fn under(mut self, law: SourceReference) -> Self {
        self.mandate.push(law);
        self.mandate.sort();
        self.mandate.dedup();
        self
    }

    #[must_use]
    pub fn known(mut self, known: KnownPeriod) -> Self {
        self.known = known;
        self
    }

    pub fn id(&self) -> &AuthorityId {
        &self.id
    }

    pub fn place(&self) -> &JurisdictionId {
        &self.place
    }

    pub fn kinds(&self) -> &[AuthorityKind] {
        &self.kinds
    }

    pub fn does(&self, kind: AuthorityKind) -> bool {
        self.kinds.contains(&kind)
    }

    pub fn existence(&self) -> EffectivePeriod {
        self.existence
    }

    pub fn known_period(&self) -> KnownPeriod {
        self.known
    }

    pub fn names(&self) -> &[JurisdictionName] {
        &self.names
    }

    pub fn mandate(&self) -> &[SourceReference] {
        &self.mandate
    }

    pub fn source(&self) -> &SourceReference {
        &self.source
    }

    /// Its name in a language on a day, or the last it had.
    pub fn name_on(&self, day: CivilDate, language: &str) -> Option<&str> {
        let in_language = || self.names.iter().filter(|name| name.language() == language);
        in_language()
            .find(|name| name.period().includes(day))
            .or_else(|| {
                in_language()
                    .filter(|name| name.period().ended_by(day))
                    .max_by_key(|name| name.period().until())
            })
            .map(JurisdictionName::text)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn source() -> SourceReference {
        SourceReference::new("a test").expect("a source")
    }

    #[test]
    fn an_authority_says_what_it_does_and_a_business_place_has_none() {
        let id = AuthorityId::read("test/revenue").expect("an identity");
        let place = JurisdictionId::read("test/country").expect("an identity");
        assert!(AuthorityDefinition::new(
            id.clone(),
            place.clone(),
            &[],
            EffectivePeriod::ALWAYS,
            source()
        )
        .is_err());
        let both = [
            AuthorityKind::Revenue,
            AuthorityKind::Customs,
            AuthorityKind::Revenue,
        ];
        let body =
            AuthorityDefinition::new(id.clone(), place, &both, EffectivePeriod::ALWAYS, source())
                .expect("an authority");
        assert_eq!(
            body.kinds(),
            [AuthorityKind::Revenue, AuthorityKind::Customs]
        );
        assert!(body.does(AuthorityKind::Customs) && !body.does(AuthorityKind::Court));
        let own = JurisdictionId::read("organisation/north").expect("an identity");
        assert!(
            AuthorityDefinition::new(id, own, &both, EffectivePeriod::ALWAYS, source()).is_err()
        );
    }
}
