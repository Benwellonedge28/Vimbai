//! When Vimbai knew something about a place.

use vimbai_common::temporal::CivilDate;

use super::EffectivePeriod;
use crate::JurisdictionError;

/// The day a revision was written into the register, and the day another revision replaced it, if one has. A register asked "as it was
/// known on" a day shows only the revisions it held then, so a later correction never changes an earlier answer.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct KnownPeriod(EffectivePeriod);

impl KnownPeriod {
    /// Known from the start of the register and never replaced.
    pub const ALWAYS: Self = Self(EffectivePeriod::ALWAYS);

    pub fn new(
        recorded: Option<CivilDate>,
        replaced: Option<CivilDate>,
    ) -> Result<Self, JurisdictionError> {
        EffectivePeriod::new(recorded, replaced).map(Self)
    }

    pub fn recorded(self) -> Option<CivilDate> {
        self.0.from()
    }

    pub fn replaced(self) -> Option<CivilDate> {
        self.0.until()
    }

    pub fn known_on(self, day: CivilDate) -> bool {
        self.0.includes(day)
    }

    pub(crate) fn as_period(self) -> EffectivePeriod {
        self.0
    }
}
