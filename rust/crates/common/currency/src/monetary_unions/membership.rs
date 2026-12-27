//! One member.

use crate::definition::EffectivePeriod;
use crate::jurisdiction::JurisdictionReference;

/// A place and the days it was a member. A first day that is `None` is not recorded here.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Membership {
    pub place: JurisdictionReference,
    pub period: EffectivePeriod,
}
