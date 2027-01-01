//! One entry bound to its place in the history and to the commitment before it.

use vimbai_common::validation::WorkBudget;

use crate::canonicalisation::journal_encoding::encode_journal;
use crate::foundation::errors::LedgerError;
use crate::integrity::digest::Digest;
use crate::model::entry::Entry;

/// What is stored beside an entry: its place, the commitment it follows and its own.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Committed {
    pub sequence: u64,
    pub predecessor: Digest,
    pub digest: Digest,
}

pub fn commit_entry(
    entry: &Entry,
    sequence: u64,
    predecessor: Digest,
    budget: &mut WorkBudget,
) -> Result<Committed, LedgerError> {
    let bytes = encode_journal(entry, sequence, &predecessor.bytes, budget)?;
    Ok(Committed {
        sequence,
        predecessor,
        digest: Digest::of(&bytes),
    })
}
