//! Carry the authenticated command into ordinary connected ledger authorisation.

use vimbai_common::hash::sha256_hex;
use vimbai_store::StoreError;

use super::provisional_evidence::ProvisionalJournal;

pub struct RevalidatedJournal<'a> {
    journal: &'a ProvisionalJournal,
    deadline: u64,
}

impl<'a> RevalidatedJournal<'a> {
    pub(crate) fn new(journal: &'a ProvisionalJournal, deadline: u64) -> Self {
        Self { journal, deadline }
    }

    pub fn journal(&self) -> &ProvisionalJournal {
        self.journal
    }
    pub fn deadline(&self) -> u64 {
        self.deadline
    }

    /// Check the command passed to the normal ledger executor. The executor must
    /// still apply its full decision and atomic authorisation checks.
    pub fn require_input(&self, candidate: &[u8], now: u64) -> Result<(), StoreError> {
        if now >= self.deadline || sha256_hex(candidate) != self.journal.command_digest() {
            return Err(StoreError::Forbidden(
                "offline journal command changed or its admission expired".into(),
            ));
        }
        Ok(())
    }
}
