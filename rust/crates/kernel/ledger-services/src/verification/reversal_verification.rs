//! A reversal verified against its original by the kernel's mirror rule, and posted.

use crate::corrections::verification::qualified;
use crate::corrections::CorrectionKind;
use crate::journal_read::journal_reader::JournalRecord;
use crate::verification::result::Outcome;

pub fn verify(original: &JournalRecord, reversal: &JournalRecord) -> Outcome {
    match qualified(CorrectionKind::Reversal, original, reversal) {
        Ok(()) => Outcome::Pass,
        Err(why) => Outcome::Fail(why),
    }
}
