//! The checkpoint: the Book, the position in its history, the commitment there, and the format it was taken under. Its bytes are made
//! under the checkpoint purpose, so a journal commitment can never be passed off as one.
//!
//! Fields: 1 purpose, 2 format, 3 digest algorithm, 4 scope, 5 sequence, 6 the commitment at that sequence (its purpose code, then 32
//! bytes).

use vimbai_common::validation::WorkBudget;

use crate::canonicalisation::domain_separation::Purpose;
use crate::canonicalisation::encoding::Encoder;
use crate::canonicalisation::journal_encoding::{scope_record, ALGORITHM};
use crate::canonicalisation::version::FormatVersion;
use crate::foundation::errors::LedgerError;
use crate::foundation::scope::LedgerScope;
use crate::integrity::digest::Digest;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Checkpoint {
    pub scope: LedgerScope,
    /// The position of the entry it marks, counted from 1.
    pub sequence: u64,
    /// The commitment of that entry.
    pub head: Digest,
}

impl Checkpoint {
    /// The checkpoint's own digest: what a signature must be over.
    pub fn digest(&self, budget: &mut WorkBudget) -> Result<Digest, LedgerError> {
        if self.sequence == 0 {
            return Err(LedgerError::Unreadable {
                what: "a checkpoint position",
                said: "0".to_owned(),
            });
        }
        let mut out = Encoder::new(budget);
        out.number(1, u64::from(Purpose::Checkpoint.code()))?;
        out.text(2, FormatVersion::One.name())?;
        out.text(3, ALGORITHM)?;
        scope_record(&mut out, &self.scope)?;
        out.number(5, self.sequence)?;
        let mut head = Vec::with_capacity(33);
        head.push(self.head.purpose_code);
        head.extend_from_slice(&self.head.bytes);
        out.raw(6, &head)?;
        Ok(Digest::of_bytes(Purpose::Checkpoint, &out.finish()))
    }
}
