//! The union.

use super::Membership;
use crate::identity::CurrencyId;
use crate::provenance::SourceReference;
use crate::CurrencyError;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MonetaryUnion {
    name: String,
    currency: CurrencyId,
    members: Vec<Membership>,
    source: SourceReference,
}

impl MonetaryUnion {
    /// Refuses a union without a name, and one place that is a member twice on the same day.
    pub fn new(
        name: &str,
        currency: CurrencyId,
        mut members: Vec<Membership>,
        source: SourceReference,
    ) -> Result<Self, CurrencyError> {
        let name = name.trim().to_owned();
        members.sort_by_key(|one| (one.place, one.period.first()));
        let twice = members
            .windows(2)
            .any(|pair| pair[0].place == pair[1].place && pair[0].period.overlaps(pair[1].period));
        if name.is_empty() || twice {
            return Err(CurrencyError::InvalidDefinition(format!(
                "a union of {currency}"
            )));
        }
        Ok(Self {
            name,
            currency,
            members,
            source,
        })
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn currency(&self) -> &CurrencyId {
        &self.currency
    }

    /// Every membership there ever was, in the order of the places.
    pub fn members(&self) -> &[Membership] {
        &self.members
    }

    pub fn source(&self) -> &SourceReference {
        &self.source
    }
}
