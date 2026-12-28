//! The file.

use serde::{Deserialize, Serialize};

use crate::interoperability::RegisterDocument;
use crate::registry::CurrencyRegistry;
use crate::CurrencyError;

const SCHEMA: &str = "vimbai.currency.register/1";

/// The whole register is about half a megabyte. A file far larger than that is not read.
const LARGEST_FILE: usize = 16 * 1024 * 1024;

/// A whole register, not only what is new, so that nothing depends on which updates came before.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct UpdatePackage {
    schema: String,
    /// The first update is 1. A later one has a higher number.
    pub number: u32,
    pub made_on: String,
    /// The register the program came with when this was made. A newer program has a newer one and refuses this file.
    pub(super) made_for: String,
    /// The identity of `register`. One changed letter gives another.
    pub(super) content: String,
    pub(super) register: RegisterDocument,
}

impl UpdatePackage {
    /// A file with everything `register` holds, to be edited and [sealed](Self::seal).
    pub fn of(register: &CurrencyRegistry, number: u32, made_on: &str) -> Self {
        Self {
            schema: SCHEMA.to_owned(),
            number,
            made_on: made_on.to_owned(),
            made_for: register.snapshot_id().to_string(),
            content: register.snapshot_id().to_string(),
            register: register.into(),
        }
    }

    pub fn read(text: &str) -> Result<Self, CurrencyError> {
        if text.len() > LARGEST_FILE {
            return Err(CurrencyError::InvalidUpdate("the file is too large".into()));
        }
        let read: Self = serde_json::from_str(text)
            .map_err(|error| CurrencyError::InvalidUpdate(error.to_string()))?;
        if read.schema != SCHEMA {
            return Err(CurrencyError::InvalidUpdate(format!(
                "{:?} is not a kind of file this program reads",
                read.schema
            )));
        }
        Ok(read)
    }

    /// Writes the identity of what the file now holds into it. This is for whoever makes the file, never for whoever receives it.
    pub fn seal(mut self) -> Result<Self, CurrencyError> {
        let register = CurrencyRegistry::try_from(&self.register)?;
        self.content = register.snapshot_id().to_string();
        Ok(self)
    }

    pub fn write(&self) -> Result<String, CurrencyError> {
        serde_json::to_string_pretty(self)
            .map_err(|error| CurrencyError::InvalidUpdate(error.to_string()))
    }
}
