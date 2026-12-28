//! The register the program works with.

use std::sync::OnceLock;

use vimbai_common::temporal::CivilDate;

use crate::registry::{bundled, CurrencyRegistry};
use crate::CurrencyError;

/// A register and which update it came with.
#[derive(Clone, Debug)]
pub struct Edition {
    /// Nothing for the register the program came with.
    pub number: u32,
    pub made_on: Option<CivilDate>,
    pub register: CurrencyRegistry,
}

static IN_USE: OnceLock<Edition> = OnceLock::new();

/// Chosen once, when the program starts. It never changes while it runs, so no calculation sees half of one register and half of
/// another.
pub fn edition_in_use() -> &'static Edition {
    IN_USE.get_or_init(|| Edition {
        number: 0,
        made_on: None,
        register: bundled().clone(),
    })
}

/// The register to look currencies up in.
pub fn current() -> &'static CurrencyRegistry {
    &edition_in_use().register
}

/// Puts a verified edition into use. Refused once any currency has been looked up.
pub fn activate(edition: Edition) -> Result<(), CurrencyError> {
    IN_USE
        .set(edition)
        .map_err(|_| CurrencyError::InvalidUpdate("a list of currencies is already in use".into()))
}
