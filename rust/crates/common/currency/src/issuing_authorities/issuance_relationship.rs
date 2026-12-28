//! An issuer and what it issues.

use super::AuthorityReference;
use crate::definition::EffectivePeriod;
use crate::identity::CurrencyId;
use crate::provenance::SourceReference;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Issuance {
    pub currency: CurrencyId,
    pub authority: AuthorityReference,
    pub period: EffectivePeriod,
    pub source: SourceReference,
}
