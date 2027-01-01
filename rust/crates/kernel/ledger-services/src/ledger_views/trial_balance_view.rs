//! The trial balance, over the whole chart or the accounts asked. A part of the chart gets no verdict on the whole Book.

use std::collections::BTreeSet;

use crate::journal_read::journal_reader::Journal;
use crate::trial_balance::builder::build;
use crate::trial_balance::request::TrialBalanceRequest;
use crate::trial_balance::result::TrialBalanceResult;

pub fn trial_balance(
    journal: &Journal,
    asked: &TrialBalanceRequest,
    chart: &BTreeSet<String>,
) -> TrialBalanceResult {
    build(journal, asked, chart)
}
