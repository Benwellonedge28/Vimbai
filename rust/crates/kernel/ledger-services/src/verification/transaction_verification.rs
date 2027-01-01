//! A transaction verified by the entry the ledger committed for it, not by a provider saying it succeeded.

use crate::journal_read::journal_reader::Journal;
use crate::verification::result::Outcome;

pub fn verify(journal: &Journal, transaction: &str) -> Outcome {
    if journal
        .posted
        .iter()
        .any(|entry| entry.transaction.as_deref() == Some(transaction))
    {
        Outcome::Pass
    } else {
        Outcome::Fail(format!("no posted entry carries transaction {transaction}"))
    }
}
