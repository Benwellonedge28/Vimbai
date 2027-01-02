//! The movement trial balance of a window, from one read of the posted journal. Drafts are never in it.

use std::collections::BTreeSet;

use crate::journal_read::journal_reader::Journal;
use crate::ledger_read::Window;
use crate::trial_balance::builder::build;
use crate::trial_balance::request::{Kind, TrialBalanceRequest};
use crate::trial_balance::result::TrialBalanceResult;

pub fn movement(
    journal: &Journal,
    window: &Window,
    chart: &BTreeSet<String>,
) -> TrialBalanceResult {
    build(
        journal,
        &TrialBalanceRequest {
            kind: Kind::Movement,
            window: window.clone(),
            accounts: None,
        },
        chart,
    )
}
