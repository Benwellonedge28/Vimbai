//! Checks an entry against the Book it is posted to and the entries already there.

use vimbai_common::validation::WorkBudget;

use crate::corrections::reversal::check_full_reversal;
use crate::foundation::errors::LedgerError;
use crate::foundation::identifiers::EntryId;
use crate::foundation::scope::LedgerScope;
use crate::integrity::digest::Digest;
use crate::integrity::hash_chains::{commit_entry, Committed};
use crate::invariants::double_entry::check_double_entry;
use crate::model::entry::Entry;
use crate::transaction::idempotency::{admit, Admission};

/// An entry that passed every rule, with the commitment it will be stored under. It cannot be made any other way.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ValidatedIntent {
    entry: Entry,
    commitment: Committed,
}

impl ValidatedIntent {
    pub fn entry(&self) -> &Entry {
        &self.entry
    }

    pub fn commitment(&self) -> &Committed {
        &self.commitment
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PostingOutcome {
    /// Write this, and only this.
    Post(Box<ValidatedIntent>),
    /// This operation is already posted as this entry. Write nothing.
    AlreadyPosted(EntryId),
}

/// `held` is the Book's entries in order and `head` the commitment of the last (the genesis for an empty Book), so the new entry takes
/// the next place. The first rule broken is the answer, in this order: scope, idempotency, double entry, reversal.
pub fn validate_posting(
    book: &LedgerScope,
    entry: Entry,
    held: &[Entry],
    head: Digest,
    budget: &mut WorkBudget,
) -> Result<PostingOutcome, LedgerError> {
    book.require(&entry.scope)?;
    // the history given must be this Book's own; another Book's entries never stand as its repeats or its originals
    for one in held {
        book.require(&one.scope)?;
    }
    if let Admission::Repeat(earlier) = admit(held, &entry, budget)? {
        return Ok(PostingOutcome::AlreadyPosted(earlier));
    }
    check_double_entry(&entry)?;
    if entry.reverses.is_some() {
        check_full_reversal(&entry, held)?;
    }
    let commitment = commit_entry(&entry, held.len() as u64 + 1, head, budget)?;
    Ok(PostingOutcome::Post(Box::new(ValidatedIntent {
        entry,
        commitment,
    })))
}
