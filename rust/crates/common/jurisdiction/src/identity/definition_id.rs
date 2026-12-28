//! One written version of what is known about a place.

use std::fmt;

use super::JurisdictionId;

/// A place and the number of the revision, counted from 1. A revision is never changed; a correction is a new one.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct JurisdictionDefinitionId {
    jurisdiction: JurisdictionId,
    revision: u32,
}

impl JurisdictionDefinitionId {
    pub fn new(
        jurisdiction: JurisdictionId,
        revision: u32,
    ) -> Result<Self, crate::JurisdictionError> {
        if revision == 0 {
            return Err(crate::JurisdictionError::Definition(format!(
                "the revisions of {jurisdiction} are counted from 1"
            )));
        }
        Ok(Self {
            jurisdiction,
            revision,
        })
    }

    pub fn jurisdiction(&self) -> &JurisdictionId {
        &self.jurisdiction
    }

    pub fn revision(&self) -> u32 {
        self.revision
    }
}

impl fmt::Display for JurisdictionDefinitionId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}@{}", self.jurisdiction, self.revision)
    }
}
