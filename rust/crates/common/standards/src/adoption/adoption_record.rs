//! That a body adopted an edition for a place, when, and from when it applies there.

use vimbai_common::temporal::CivilDate;
use vimbai_jurisdiction::identity::JurisdictionId;

use crate::identity::{AuthorityId, EditionId};
use crate::StandardsError;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AdoptionMethod {
    Full,
    Modified,
    Partial,
}

/// Adopted is not applicable: an adoption says from which day the edition applies in the place, and it never applies there sooner.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AdoptionRecord {
    pub edition: EditionId,
    pub place: JurisdictionId,
    pub adopted_by: AuthorityId,
    pub adopted_on: CivilDate,
    pub applies_from: CivilDate,
    pub method: AdoptionMethod,
    pub source: String,
}

impl AdoptionRecord {
    pub fn check(self) -> Result<Self, StandardsError> {
        if self.applies_from < self.adopted_on {
            return Err(StandardsError::Definition(format!(
                "{} cannot apply in {} before it was adopted there",
                self.edition, self.place
            )));
        }
        if self.source.trim().is_empty() {
            return Err(StandardsError::Definition(format!(
                "the adoption of {} says nothing of its source",
                self.edition
            )));
        }
        Ok(self)
    }
}
