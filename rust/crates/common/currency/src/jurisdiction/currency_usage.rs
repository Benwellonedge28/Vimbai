//! One use of one currency in one place.

use super::JurisdictionReference;
use crate::definition::EffectivePeriod;
use crate::identity::CurrencyId;
use crate::provenance::SourceReference;

/// What a currency is in a place. This crate gives no legal advice: a role says what the source says.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum UsageRole {
    /// The place's own money.
    Official,
    /// Shared with the other members of a monetary union.
    Union,
    /// The money of the state the territory belongs to or is associated with.
    Territorial,
    /// Another state's money, taken as the official one.
    ForeignOfficial,
    /// Another money the law accepts beside the official one.
    LegalTender,
}

impl UsageRole {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Official => "official",
            Self::Union => "union",
            Self::Territorial => "territorial",
            Self::ForeignOfficial => "foreign_official",
            Self::LegalTender => "legal_tender",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CurrencyUsage {
    pub place: JurisdictionReference,
    pub currency: CurrencyId,
    pub role: UsageRole,
    pub period: EffectivePeriod,
    pub source: SourceReference,
}
