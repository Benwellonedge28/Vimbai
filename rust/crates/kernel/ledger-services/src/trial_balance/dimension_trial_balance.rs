//! A trial balance of a part of a Book (one department, one project) is said to be a part. It need not balance, and it is not judged.

use std::collections::BTreeSet;

use crate::journal_read::journal_reader::Journal;
use crate::trial_balance::builder::build;
use crate::trial_balance::request::TrialBalanceRequest;
use crate::trial_balance::result::TrialBalanceResult;

pub fn for_accounts(
    journal: &Journal,
    request: &TrialBalanceRequest,
    accounts: Vec<String>,
    chart: &BTreeSet<String>,
) -> TrialBalanceResult {
    let narrowed = TrialBalanceRequest {
        accounts: Some(accounts),
        ..request.clone()
    };
    build(journal, &narrowed, chart)
}
