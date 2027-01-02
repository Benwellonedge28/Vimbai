//! A trial balance with adjustments: only posted adjustments are in it. Adjustments someone proposed are shown beside it, apart, and
//! change none of its figures.

use std::collections::BTreeSet;

use crate::journal_read::journal_reader::{Journal, JournalRecord};
use crate::trial_balance::builder::build;
use crate::trial_balance::request::TrialBalanceRequest;
use crate::trial_balance::result::TrialBalanceResult;

pub struct Adjusted {
    pub trial_balance: TrialBalanceResult,
    pub proposed: Vec<JournalRecord>,
}

pub fn adjusted(
    journal: &Journal,
    request: &TrialBalanceRequest,
    chart: &BTreeSet<String>,
) -> Adjusted {
    Adjusted {
        trial_balance: build(journal, request, chart),
        proposed: journal.pending.clone(),
    }
}
