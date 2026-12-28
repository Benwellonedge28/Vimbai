//! One revision of what is known about a place.

use vimbai_common::temporal::CivilDate;

use super::{JurisdictionKind, JurisdictionName};
use crate::identity::{ExternalIdentifier, JurisdictionDefinitionId, JurisdictionId};
use crate::provenance::SourceReference;
use crate::temporal::{EffectivePeriod, KnownPeriod};
use crate::JurisdictionError;

/// A code given to a place for a time. A list may give the same code to another place later.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CodeAssignment {
    pub code: ExternalIdentifier,
    pub period: EffectivePeriod,
}

/// What one revision says about a place: its sort, the days it existed, its names and codes, and where that comes from. It holds no
/// tax rates, no balances, no entries and nothing about people.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct JurisdictionDefinition {
    id: JurisdictionDefinitionId,
    kind: JurisdictionKind,
    existence: EffectivePeriod,
    known: KnownPeriod,
    names: Vec<JurisdictionName>,
    codes: Vec<CodeAssignment>,
    source: SourceReference,
}

impl JurisdictionDefinition {
    pub fn new(
        id: JurisdictionDefinitionId,
        kind: JurisdictionKind,
        existence: EffectivePeriod,
        source: SourceReference,
    ) -> Result<Self, JurisdictionError> {
        if kind == JurisdictionKind::Organisational
            && id.jurisdiction().namespace().can_hold_public_authority()
        {
            return Err(JurisdictionError::Definition(format!(
                "{} is a place a business keeps for itself, so it belongs in a namespace of its own, such as organisation",
                id.jurisdiction()
            )));
        }
        if kind != JurisdictionKind::Organisational
            && !id.jurisdiction().namespace().can_hold_public_authority()
        {
            return Err(JurisdictionError::Definition(format!(
                "{} is in a namespace a business keeps, so it cannot be a {kind}",
                id.jurisdiction()
            )));
        }
        Ok(Self {
            id,
            kind,
            existence,
            known: KnownPeriod::ALWAYS,
            names: Vec::new(),
            codes: Vec::new(),
            source,
        })
    }

    /// A name for some of the days the place existed. Two names in one language may not be in use on the same day.
    pub fn named(mut self, name: JurisdictionName) -> Result<Self, JurisdictionError> {
        if !name.period().overlaps(self.existence) {
            return Err(JurisdictionError::Definition(format!(
                "{} is named {:?} for days on which it did not exist",
                self.id,
                name.text()
            )));
        }
        let clash = self.names.iter().find(|held| {
            held.language() == name.language() && held.period().overlaps(name.period())
        });
        if let Some(held) = clash {
            return Err(JurisdictionError::Definition(format!(
                "{} cannot be called both {:?} and {:?} in {} on the same day",
                self.id,
                held.text(),
                name.text(),
                name.language()
            )));
        }
        self.names.push(name);
        self.names.sort();
        Ok(self)
    }

    /// A code for some of the days the place existed. One list gives a place one code on a day.
    pub fn coded(
        mut self,
        code: ExternalIdentifier,
        period: EffectivePeriod,
    ) -> Result<Self, JurisdictionError> {
        let clash = self
            .codes
            .iter()
            .find(|held| held.code.scheme() == code.scheme() && held.period.overlaps(period));
        if let Some(held) = clash {
            return Err(JurisdictionError::Definition(format!(
                "{} cannot have both {} and {} on the same day",
                self.id, held.code, code
            )));
        }
        self.codes.push(CodeAssignment { code, period });
        self.codes.sort();
        Ok(self)
    }

    /// The days on which the register held this revision. Without it, a revision has been known from the start and still is.
    #[must_use]
    pub fn known(mut self, known: KnownPeriod) -> Self {
        self.known = known;
        self
    }

    pub fn id(&self) -> &JurisdictionDefinitionId {
        &self.id
    }

    pub fn jurisdiction(&self) -> &JurisdictionId {
        self.id.jurisdiction()
    }

    pub fn kind(&self) -> JurisdictionKind {
        self.kind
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

    pub fn codes(&self) -> &[CodeAssignment] {
        &self.codes
    }

    pub fn source(&self) -> &SourceReference {
        &self.source
    }

    /// Its name in a language on a day. When it had none then, the name it had last; a place that no longer exists keeps the name it
    /// was known by. `None` when it never had a name in that language.
    pub fn name_on(&self, day: CivilDate, language: &str) -> Option<&str> {
        let in_language = || self.names.iter().filter(|name| name.language() == language);
        in_language()
            .find(|name| name.period().includes(day))
            .or_else(|| {
                in_language()
                    .filter(|name| name.period().ended_by(day))
                    .max_by_key(|name| name.period().until())
            })
            .or_else(|| in_language().min_by_key(|name| name.period().from()))
            .map(JurisdictionName::text)
    }

    /// The codes it had on a day.
    pub fn codes_on(&self, day: CivilDate) -> impl Iterator<Item = &ExternalIdentifier> {
        self.codes
            .iter()
            .filter(move |held| held.period.includes(day))
            .map(|held| &held.code)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::identity::CodeScheme;
    use crate::tests::day;

    fn eswatini() -> JurisdictionDefinition {
        let id = JurisdictionId::read("vimbai/sz").expect("an identity");
        let renamed = Some(day("2018-04-19"));
        let source = SourceReference::new("Vimbai's own table").expect("a source");
        let before = EffectivePeriod::new(None, renamed).expect("a period");
        let after = EffectivePeriod::new(renamed, None).expect("a period");
        JurisdictionDefinition::new(
            JurisdictionDefinitionId::new(id, 1).expect("a revision"),
            JurisdictionKind::CountryOrTerritory,
            EffectivePeriod::ALWAYS,
            source,
        )
        .and_then(|one| one.named(JurisdictionName::new("en", "Swaziland", before)?))
        .and_then(|one| one.named(JurisdictionName::new("en", "Eswatini", after)?))
        .and_then(|one| {
            one.coded(
                ExternalIdentifier::new(CodeScheme::alpha2(), "SZ")?,
                EffectivePeriod::ALWAYS,
            )
        })
        .expect("a place")
    }

    #[test]
    fn a_renamed_place_keeps_its_identity_and_its_old_name_for_old_days() {
        let place = eswatini();
        assert_eq!(place.name_on(day("2010-01-01"), "en"), Some("Swaziland"));
        assert_eq!(place.name_on(day("2018-04-19"), "en"), Some("Eswatini"));
        assert_eq!(
            place.name_on(day("2018-04-19"), "sn"),
            None,
            "no name is made up in another language"
        );
        assert_eq!(place.jurisdiction().to_string(), "vimbai/sz");
        assert_eq!(
            place
                .codes_on(day("2010-01-01"))
                .map(ExternalIdentifier::value)
                .collect::<Vec<_>>(),
            ["SZ"]
        );
    }

    #[test]
    fn two_names_or_two_codes_of_one_list_on_one_day_are_refused() {
        let both = JurisdictionName::new("en", "Ngwane", EffectivePeriod::ALWAYS).expect("a name");
        assert!(eswatini().named(both).is_err());
        let code = ExternalIdentifier::new(CodeScheme::alpha2(), "SW").expect("a code");
        assert!(eswatini().coded(code, EffectivePeriod::ALWAYS).is_err());
    }

    #[test]
    fn a_business_cannot_make_a_country_and_a_country_is_not_a_business_note() {
        let source = SourceReference::new("our own note").expect("a source");
        let revision = |text: &str| {
            JurisdictionDefinitionId::new(JurisdictionId::read(text).expect("an identity"), 1)
                .expect("a revision")
        };
        let make = |text: &str, kind| {
            JurisdictionDefinition::new(
                revision(text),
                kind,
                EffectivePeriod::ALWAYS,
                source.clone(),
            )
        };
        assert!(make("organisation/north", JurisdictionKind::CountryOrTerritory).is_err());
        assert!(make("vimbai/north", JurisdictionKind::Organisational).is_err());
        assert!(make("organisation/north", JurisdictionKind::Organisational).is_ok());
    }
}
