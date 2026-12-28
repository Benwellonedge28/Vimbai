//! Which authority took over from which.

use crate::identity::AuthorityId;
use crate::provenance::SourceReference;
use crate::temporal::{EffectivePeriod, KnownPeriod};
use crate::JurisdictionError;

/// The later authority took over the work of the earlier one from a day. A renamed body is the same authority, not a successor.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct AuthoritySuccession {
    pub later: AuthorityId,
    pub earlier: AuthorityId,
    pub period: EffectivePeriod,
    pub known: KnownPeriod,
    pub source: SourceReference,
}

impl AuthoritySuccession {
    pub fn new(
        later: AuthorityId,
        earlier: AuthorityId,
        period: EffectivePeriod,
        source: SourceReference,
    ) -> Result<Self, JurisdictionError> {
        if later == earlier {
            return Err(JurisdictionError::Definition(format!(
                "{later} cannot take over from itself"
            )));
        }
        Ok(Self {
            later,
            earlier,
            period,
            known: KnownPeriod::ALWAYS,
            source,
        })
    }
}
