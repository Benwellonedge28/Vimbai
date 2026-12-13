//! Match an independently verified journal prefix by position and exact head digest.

use serde::{Deserialize, Serialize};
use vimbai_store::StoreError;

use crate::policies::versioning::epoch::validate_revision;

const ZERO_HEAD: &str = "0000000000000000000000000000000000000000000000000000000000000000";

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct LedgerPrefix {
    entries: u64,
    head_sha256: String,
}

impl LedgerPrefix {
    /// The caller obtains the count and head from a complete, successful journal walk.
    pub fn from_verified_walk(entries: u64, head_sha256: String) -> Result<Self, StoreError> {
        let prefix = Self {
            entries,
            head_sha256,
        };
        prefix.validate()?;
        Ok(prefix)
    }

    pub(crate) fn validate(&self) -> Result<(), StoreError> {
        validate_revision(&self.head_sha256)?;
        if (self.entries == 0) != (self.head_sha256 == ZERO_HEAD) {
            return Err(vimbai_store::read::refused(
                "checkpoint count does not match a journal head",
            ));
        }
        Ok(())
    }

    pub fn entries(&self) -> u64 {
        self.entries
    }

    pub fn require_match(&self, witnessed: &Self) -> Result<(), StoreError> {
        witnessed.validate()?;
        if self != witnessed {
            return Err(StoreError::Conflict(
                "journal does not match its independent checkpoint".into(),
            ));
        }
        Ok(())
    }
}
