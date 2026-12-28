//! The places a business or a deal is in, each with what it is there for.

use std::fmt;

use vimbai_common::temporal::CivilDate;

use crate::identity::JurisdictionId;
use crate::temporal::EffectivePeriod;
use crate::JurisdictionError;

/// Why a place is named. A business may be incorporated in one place, work in a second and sell into a third, and none of these
/// follows from another. Tax residence is decided by Taxation; here it is only the place that Taxation, or the business, names.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ContextKind {
    Citizenship,
    Residence,
    Domicile,
    TaxResidency,
    Incorporation,
    Establishment,
    Operations,
    AssetLocation,
    TransactionLocation,
    ServiceLocation,
    DeliveryLocation,
    GoverningLaw,
    LegalVenue,
    DataLocation,
    Regulatory,
}

impl ContextKind {
    pub const ALL: [Self; 15] = [
        Self::Citizenship,
        Self::Residence,
        Self::Domicile,
        Self::TaxResidency,
        Self::Incorporation,
        Self::Establishment,
        Self::Operations,
        Self::AssetLocation,
        Self::TransactionLocation,
        Self::ServiceLocation,
        Self::DeliveryLocation,
        Self::GoverningLaw,
        Self::LegalVenue,
        Self::DataLocation,
        Self::Regulatory,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::Citizenship => "citizenship",
            Self::Residence => "residence",
            Self::Domicile => "domicile",
            Self::TaxResidency => "tax_residency",
            Self::Incorporation => "incorporation",
            Self::Establishment => "establishment",
            Self::Operations => "operations",
            Self::AssetLocation => "asset_location",
            Self::TransactionLocation => "transaction_location",
            Self::ServiceLocation => "service_location",
            Self::DeliveryLocation => "delivery_location",
            Self::GoverningLaw => "governing_law",
            Self::LegalVenue => "legal_venue",
            Self::DataLocation => "data_location",
            Self::Regulatory => "regulatory",
        }
    }

    pub fn read(text: &str) -> Result<Self, JurisdictionError> {
        Self::ALL
            .into_iter()
            .find(|kind| kind.name() == text.trim())
            .ok_or_else(|| JurisdictionError::unreadable("a reason for naming a place", text))
    }
}

impl fmt::Display for ContextKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

/// One place named for one reason, for the days it holds.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct ContextEntry {
    pub kind: ContextKind,
    pub place: JurisdictionId,
    pub period: EffectivePeriod,
}

/// Everything stated about where a business or a deal is. It holds identities of places only, never a person's address.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct JurisdictionContext {
    entries: Vec<ContextEntry>,
}

impl JurisdictionContext {
    pub fn new() -> Self {
        Self::default()
    }

    /// The same place named twice for the same reason on the same days is a mistake, not two places.
    pub fn with(mut self, entry: ContextEntry) -> Result<Self, JurisdictionError> {
        let twice = self.entries.iter().any(|held| {
            held.kind == entry.kind
                && held.place == entry.place
                && held.period.overlaps(entry.period)
        });
        if twice {
            return Err(JurisdictionError::Conflict(format!(
                "{} is already named for {} on some of these days",
                entry.place, entry.kind
            )));
        }
        self.entries.push(entry);
        self.entries.sort();
        Ok(self)
    }

    pub fn entries(&self) -> &[ContextEntry] {
        &self.entries
    }

    /// The places named for this reason on a day. Several may be named; none is preferred. When none is named, that is an error: a
    /// question about where a business is incorporated is never answered with the first place that comes to hand.
    pub fn places(
        &self,
        kind: ContextKind,
        day: CivilDate,
    ) -> Result<Vec<&ContextEntry>, JurisdictionError> {
        let found: Vec<&ContextEntry> = self
            .entries
            .iter()
            .filter(|entry| entry.kind == kind && entry.period.includes(day))
            .collect();
        if found.is_empty() {
            return Err(JurisdictionError::MissingContext(format!(
                "the place of {kind} on {day}"
            )));
        }
        Ok(found)
    }

    /// Every entry that holds on a day, in the order of the reasons.
    pub fn on(&self, day: CivilDate) -> impl Iterator<Item = &ContextEntry> {
        self.entries
            .iter()
            .filter(move |entry| entry.period.includes(day))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::day;

    fn entry(kind: ContextKind, place: &str) -> ContextEntry {
        ContextEntry {
            kind,
            place: JurisdictionId::read(place).expect("an identity"),
            period: EffectivePeriod::ALWAYS,
        }
    }

    #[test]
    fn each_reason_has_its_own_places_and_a_reason_not_given_is_an_error() {
        // works in one place, lives in a second, sells into a third
        let context = JurisdictionContext::new()
            .with(entry(ContextKind::Operations, "test/a"))
            .and_then(|one| one.with(entry(ContextKind::Residence, "test/b")))
            .and_then(|one| one.with(entry(ContextKind::DeliveryLocation, "test/c")))
            .expect("a context");
        let places = |kind| -> Vec<String> {
            context
                .places(kind, day("2026-12-28"))
                .expect("places")
                .into_iter()
                .map(|one| one.place.to_string())
                .collect()
        };
        assert_eq!(places(ContextKind::DeliveryLocation), ["test/c"]);
        assert_eq!(places(ContextKind::Residence), ["test/b"]);
        assert!(matches!(
            context.places(ContextKind::Incorporation, day("2026-12-28")),
            Err(JurisdictionError::MissingContext(_))
        ));
        assert!(context
            .clone()
            .with(entry(ContextKind::Residence, "test/b"))
            .is_err());
    }
}
