//! One claimant's position on one place, for a time, from one source.

use super::RecognitionPosition;
use crate::identity::JurisdictionId;
use crate::provenance::SourceReference;
use crate::temporal::{EffectivePeriod, KnownPeriod, TemporalQuery};
use crate::JurisdictionError;

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct RecognitionClaim {
    claimant: JurisdictionId,
    subject: JurisdictionId,
    position: RecognitionPosition,
    period: EffectivePeriod,
    known: KnownPeriod,
    source: SourceReference,
}

impl RecognitionClaim {
    pub fn new(
        claimant: JurisdictionId,
        position: RecognitionPosition,
        subject: JurisdictionId,
        period: EffectivePeriod,
        source: SourceReference,
    ) -> Result<Self, JurisdictionError> {
        if claimant == subject {
            return Err(JurisdictionError::Definition(format!(
                "{claimant} cannot take a position on itself"
            )));
        }
        if !claimant.namespace().can_hold_public_authority() {
            return Err(JurisdictionError::Definition(format!(
                "{claimant} is a place a business keeps for itself, so it recognises and claims nothing"
            )));
        }
        Ok(Self {
            claimant,
            subject,
            position,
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

    pub fn claimant(&self) -> &JurisdictionId {
        &self.claimant
    }

    pub fn subject(&self) -> &JurisdictionId {
        &self.subject
    }

    pub fn position(&self) -> RecognitionPosition {
        self.position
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
}

/// Every position taken on a place on the day, as known then, in a fixed order that does not depend on the order they were written
/// down. They are not weighed against each other: two claimants that disagree both stay.
pub fn claims_about<'a>(
    claims: &'a [RecognitionClaim],
    subject: &JurisdictionId,
    query: TemporalQuery,
) -> Vec<&'a RecognitionClaim> {
    let mut found: Vec<&RecognitionClaim> = claims
        .iter()
        .filter(|one| &one.subject == subject && query.sees(one.period, one.known))
        .collect();
    found.sort();
    found
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::day;

    fn place(key: &str) -> JurisdictionId {
        JurisdictionId::read(&format!("test/{key}")).expect("an identity")
    }

    fn claim(claimant: &str, position: RecognitionPosition, source: &str) -> RecognitionClaim {
        RecognitionClaim::new(
            place(claimant),
            position,
            place("island"),
            EffectivePeriod::ALWAYS,
            SourceReference::new(source).expect("a source"),
        )
        .expect("a claim")
    }

    #[test]
    fn two_claimants_that_disagree_both_stay_in_the_same_order_whatever_order_they_came_in() {
        let one = claim(
            "north",
            RecognitionPosition::Claims,
            "the north's constitution",
        );
        let other = claim(
            "south",
            RecognitionPosition::Administers,
            "the south's census",
        );
        let first = [one.clone(), other.clone()];
        let second = [other, one];
        let today = TemporalQuery::on(day("2026-12-28"));
        let read = |claims: &[RecognitionClaim]| -> Vec<String> {
            claims_about(claims, &place("island"), today)
                .iter()
                .map(|one| format!("{} {}", one.claimant(), one.position()))
                .collect()
        };
        assert_eq!(
            read(&first),
            ["test/north claims", "test/south administers"]
        );
        assert_eq!(read(&first), read(&second));
        assert!(RecognitionClaim::new(
            JurisdictionId::read("organisation/club").expect("an identity"),
            RecognitionPosition::Recognises,
            place("island"),
            EffectivePeriod::ALWAYS,
            SourceReference::new("our note").expect("a source"),
        )
        .is_err());
    }
}
