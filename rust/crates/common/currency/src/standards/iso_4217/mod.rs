//! Currencies with a code of ISO 4217.
//!
//! This is not a copy of the official lists, whose terms of use are not clear. The currencies in use come from the table Vimbai already
//! had; those that ended, and those that replaced them, were added one by one from laws and notices of central banks.

mod active;
mod special_codes;
mod withdrawn;

pub(crate) use active::day;

use crate::definition::CurrencyDefinition;
use crate::redenomination::Redenomination;
use crate::CurrencyError;

pub(crate) fn every_currency(
) -> Result<(Vec<CurrencyDefinition>, Vec<Redenomination>), CurrencyError> {
    let mut definitions = active::in_use()?;
    definitions.extend(special_codes::set_aside()?);
    definitions.extend(withdrawn::ended()?);
    Ok((definitions, withdrawn::changes()?))
}
