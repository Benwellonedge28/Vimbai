//! What sort of place.

use std::fmt;

use crate::JurisdictionError;

/// The sort of place, as its source describes it. Whether a place is a state, who governs it and who recognises it are separate
/// claims with their own sources; the sort says nothing about them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum JurisdictionKind {
    /// A place with a code of ISO 3166-1: a country, or a territory with a code of its own.
    CountryOrTerritory,
    /// A province, state, district or city inside another place.
    Subdivision,
    /// A union or community of places, such as a customs union.
    Supranational,
    /// A free zone, a free port or another area with rules of its own.
    Special,
    /// An area that exists for one purpose, such as a tax or customs area, which need not follow any border.
    Functional,
    /// A place a business keeps for itself, such as a sales region. It is not a place where public law is made.
    Organisational,
}

impl JurisdictionKind {
    pub const ALL: [Self; 6] = [
        Self::CountryOrTerritory,
        Self::Subdivision,
        Self::Supranational,
        Self::Special,
        Self::Functional,
        Self::Organisational,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::CountryOrTerritory => "country_or_territory",
            Self::Subdivision => "subdivision",
            Self::Supranational => "supranational",
            Self::Special => "special",
            Self::Functional => "functional",
            Self::Organisational => "organisational",
        }
    }

    pub fn read(text: &str) -> Result<Self, JurisdictionError> {
        Self::ALL
            .into_iter()
            .find(|kind| kind.name() == text.trim())
            .ok_or_else(|| JurisdictionError::unreadable("a sort of place", text))
    }
}

impl fmt::Display for JurisdictionKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}
