//! One relationship between two places, for a time.

use crate::identity::JurisdictionId;
use crate::provenance::SourceReference;
use crate::relationships::RelationshipKind;
use crate::temporal::{EffectivePeriod, KnownPeriod, TemporalQuery};
use crate::JurisdictionError;

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Relationship {
    from: JurisdictionId,
    kind: RelationshipKind,
    to: JurisdictionId,
    period: EffectivePeriod,
    known: KnownPeriod,
    source: SourceReference,
}

impl Relationship {
    pub fn new(
        from: JurisdictionId,
        kind: RelationshipKind,
        to: JurisdictionId,
        period: EffectivePeriod,
        source: SourceReference,
    ) -> Result<Self, JurisdictionError> {
        if from == to {
            return Err(JurisdictionError::Definition(format!(
                "{from} cannot be {kind} itself"
            )));
        }
        Ok(Self {
            from,
            kind,
            to,
            period,
            known: KnownPeriod::ALWAYS,
            source,
        })
    }

    #[must_use]
    pub fn known(mut self, known: KnownPeriod) -> Self {
        self.known = known;
        self
    }

    pub fn from(&self) -> &JurisdictionId {
        &self.from
    }

    pub fn kind(&self) -> RelationshipKind {
        self.kind
    }

    pub fn to(&self) -> &JurisdictionId {
        &self.to
    }

    pub fn period(&self) -> EffectivePeriod {
        self.period
    }

    pub fn known_period(&self) -> KnownPeriod {
        self.known
    }

    pub fn source(&self) -> &SourceReference {
        &self.source
    }

    pub fn seen_by(&self, query: TemporalQuery) -> bool {
        query.sees(self.period, self.known)
    }
}
