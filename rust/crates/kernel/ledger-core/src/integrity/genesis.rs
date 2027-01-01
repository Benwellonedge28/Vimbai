//! The start of a Book's format 1 history: a commitment to its scope, so two Books never start the same way.

use vimbai_common::validation::WorkBudget;

use crate::canonicalisation::encoding::Encoder;
use crate::canonicalisation::journal_encoding::scope_record;
use crate::canonicalisation::{FormatVersion, Purpose};
use crate::foundation::errors::LedgerError;
use crate::foundation::scope::LedgerScope;
use crate::integrity::digest::Digest;

pub fn genesis(scope: &LedgerScope, budget: &mut WorkBudget) -> Result<Digest, LedgerError> {
    let mut out = Encoder::new(budget);
    out.number(1, u64::from(Purpose::Genesis.code()))?;
    out.text(2, FormatVersion::One.name())?;
    scope_record(&mut out, scope)?;
    Ok(Digest::of_bytes(Purpose::Genesis, &out.finish()))
}
