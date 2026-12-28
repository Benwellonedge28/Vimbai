//! What a question about a code can come to.

use crate::identity::{ExternalIdentifier, JurisdictionId};
use crate::temporal::EffectivePeriod;

/// A place a code could mean, with the code as its list writes it and the days it had it.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Candidate {
    pub place: JurisdictionId,
    pub code: ExternalIdentifier,
    pub period: EffectivePeriod,
}

/// The outcome. Only `Resolved` names one place; the others say why none was chosen.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Resolution {
    /// One place had the code on the day, as the register knew it.
    Resolved(Candidate),
    /// Several places had the code on the day, in different lists. Name the list to choose.
    Ambiguous(Vec<Candidate>),
    /// No place had the code on the day, but these had it on other days.
    HistoricalOnly(Vec<Candidate>),
    /// No place in the register has had the code.
    Unknown,
}

impl Resolution {
    pub fn outcome(&self) -> &'static str {
        match self {
            Self::Resolved(_) => "resolved",
            Self::Ambiguous(_) => "ambiguous",
            Self::HistoricalOnly(_) => "historical_only",
            Self::Unknown => "unknown",
        }
    }

    pub fn candidates(&self) -> &[Candidate] {
        match self {
            Self::Resolved(one) => std::slice::from_ref(one),
            Self::Ambiguous(all) | Self::HistoricalOnly(all) => all,
            Self::Unknown => &[],
        }
    }
}
