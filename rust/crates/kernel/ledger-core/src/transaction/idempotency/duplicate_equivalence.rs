//! Two sendings of one operation are the same when their entries encode to the same bytes. A repeat posts nothing new; other content
//! under an operation already posted is refused, and the first stands.

use vimbai_common::validation::WorkBudget;

use crate::canonicalisation::encoding::Encoder;
use crate::canonicalisation::journal_encoding::entry_record;
use crate::canonicalisation::Purpose;
use crate::foundation::errors::LedgerError;
use crate::foundation::identifiers::EntryId;
use crate::integrity::digest::Digest;
use crate::model::entry::Entry;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Admission {
    New,
    /// Already posted as this entry; nothing more is done.
    Repeat(EntryId),
}

/// The digest of an entry's own fields, without its place in the history.
pub fn content_digest(entry: &Entry, budget: &mut WorkBudget) -> Result<Digest, LedgerError> {
    let mut out = Encoder::new(budget);
    entry_record(&mut out, 1, entry)?;
    Ok(Digest::of_bytes(Purpose::Transaction, &out.finish()))
}

/// `held` is every entry already posted in the Book.
pub fn admit(
    held: &[Entry],
    arriving: &Entry,
    budget: &mut WorkBudget,
) -> Result<Admission, LedgerError> {
    // an operation is one request in one Book: the same id in another Book is another request
    let mine = |one: &&Entry| one.scope == arriving.scope;
    let Some(earlier) = held
        .iter()
        .filter(mine)
        .find(|one| one.operation == arriving.operation)
    else {
        if held.iter().filter(mine).any(|one| one.id == arriving.id) {
            return Err(LedgerError::DuplicateEntry {
                entry: arriving.id.to_string(),
            });
        }
        return Ok(Admission::New);
    };
    if content_digest(earlier, budget)? == content_digest(arriving, budget)? {
        return Ok(Admission::Repeat(earlier.id.clone()));
    }
    Err(LedgerError::ConflictingRepeat {
        operation: arriving.operation.to_string(),
    })
}
