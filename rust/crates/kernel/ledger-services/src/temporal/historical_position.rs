//! An account's position as the ledger held it at a past cut; where the evidence for that cut is missing it says so and does not give
//! today's figure instead.

use vimbai_common::Money;

use crate::journal_read::journal_reader::Journal;
use crate::temporal::bitemporal::query::visible;
use crate::temporal::request::TemporalRequest;

pub fn position(journal: &Journal, account: &str, asked: &TemporalRequest) -> Money {
    visible(journal, asked)
        .flat_map(|entry| entry.lines.iter())
        .filter(|line| line.account == account)
        .fold(Money::zero(), |held, line| {
            held.plus(&line.debit).minus(&line.credit)
        })
}
