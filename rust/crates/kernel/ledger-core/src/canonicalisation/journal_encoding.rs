//! A journal entry under format 1. The field numbers here are fixed: changing one is a new format.
//!
//! Header: 1 purpose, 2 format, 3 digest algorithm, 4 scope, 5 sequence, 6 predecessor (32 bytes), 7 the entry.
//! Entry: 1 id, 2 operation, 3 effective day, 4 recorded at, 5 description, 6 reference, 7 source module, 8 the entry it reverses,
//! 9 policy revision, 10 lines, 11 status. Line: 1 id, 2 account, 3 debit, 4 credit, 5 currency, 6 description, 7 dimensions (1 key, 2 value).

use vimbai_common::validation::WorkBudget;

use crate::canonicalisation::contract::CanonicalBytes;
use crate::canonicalisation::domain_separation::Purpose;
use crate::canonicalisation::encoding::Encoder;
use crate::canonicalisation::version::FormatVersion;
use crate::foundation::errors::LedgerError;
use crate::foundation::identifiers::{
    AccountId, BookId, EntryId, LineId, OperationId, OrganisationId,
};
use crate::foundation::scope::LedgerScope;
use crate::model::entry::Entry;
use crate::monetary::precision::scale_constraints::{journal_text, within_journal_scale};

pub const ALGORITHM: &str = "sha-256";

pub(crate) fn scope_record(out: &mut Encoder<'_>, scope: &LedgerScope) -> Result<(), LedgerError> {
    out.record(4, |inner| {
        inner.identifier(1, BookId::KIND, scope.book.as_str())?;
        match &scope.organisation {
            Some(one) => inner.identifier(2, OrganisationId::KIND, one.as_str()),
            None => inner.optional_text(2, None),
        }
    })
}

/// The entry's own fields: what two sendings of one operation must share to be the same.
pub fn entry_record(out: &mut Encoder<'_>, number: u16, entry: &Entry) -> Result<(), LedgerError> {
    for (at, line) in entry.lines.iter().enumerate() {
        if !within_journal_scale(&line.debit) || !within_journal_scale(&line.credit) {
            return Err(LedgerError::TooManyPlaces { line: at + 1 });
        }
    }
    out.record(number, |record| {
        record.identifier(1, EntryId::KIND, entry.id.as_str())?;
        record.identifier(2, OperationId::KIND, entry.operation.as_str())?;
        match entry.effective {
            Some(day) => record.date(3, &day.to_string())?,
            None => record.optional_text(3, None)?,
        }
        record.text(4, &entry.recorded_at)?;
        record.optional_text(5, entry.description.as_deref())?;
        record.optional_text(6, entry.reference.as_deref())?;
        record.text(7, &entry.source_module)?;
        match &entry.reverses {
            Some(one) => record.identifier(8, EntryId::KIND, one.as_str())?,
            None => record.optional_text(8, None)?,
        }
        record.number(9, u64::from(entry.policy_revision))?;
        record.list(10, &entry.lines, |item, line| {
            item.identifier(1, LineId::KIND, line.id.as_str())?;
            item.identifier(2, AccountId::KIND, line.account.as_str())?;
            item.amount(3, &journal_text(&line.debit))?;
            item.amount(4, &journal_text(&line.credit))?;
            item.text(5, &line.currency)?;
            item.optional_text(6, line.description.as_deref())?;
            let dimensions: Vec<(&String, &String)> = line.dimensions.iter().collect();
            item.list(7, &dimensions, |pair, (key, value)| {
                pair.text(1, key)?;
                pair.text(2, value)
            })
        })?;
        record.text(11, &entry.status)
    })
}

/// The whole committed bytes of an entry at a place in its Book's history, after the commitment before it.
pub fn encode_journal(
    entry: &Entry,
    sequence: u64,
    predecessor: &[u8; 32],
    budget: &mut WorkBudget,
) -> Result<CanonicalBytes, LedgerError> {
    let mut out = Encoder::new(budget);
    out.number(1, u64::from(Purpose::Journal.code()))?;
    out.text(2, FormatVersion::One.name())?;
    out.text(3, ALGORITHM)?;
    scope_record(&mut out, &entry.scope)?;
    out.number(5, sequence)?;
    out.raw(6, predecessor)?;
    entry_record(&mut out, 7, entry)?;
    Ok(CanonicalBytes::new(
        out.finish(),
        FormatVersion::One,
        Purpose::Journal,
        entry.scope.clone(),
    ))
}
