//! An entry verified whole: its lines present and balanced by the kernel's rule.

use crate::journal_read::journal_reader::JournalRecord;
use crate::journal_read::verification::structure::problems;
use crate::verification::result::Outcome;

pub fn verify(entry: &JournalRecord) -> Outcome {
    let found = problems(entry);
    if found.is_empty() {
        Outcome::Pass
    } else {
        Outcome::Fail(found.join("; "))
    }
}
