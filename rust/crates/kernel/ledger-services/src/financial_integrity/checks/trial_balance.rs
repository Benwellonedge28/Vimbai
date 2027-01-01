//! The whole Book's trial balance at the cut balances, by the kernel's verdict. A run over part of a Book has no verdict to give.

use crate::financial_integrity::check_status::Status;
use crate::financial_integrity::evidence::Evidence;
use crate::ledger_read::ledger_window::Window;
use crate::trial_balance::builder::build;
use crate::trial_balance::request::{Kind, TrialBalanceRequest};

pub fn check(evidence: &Evidence) -> Status {
    let request = TrialBalanceRequest {
        kind: Kind::Closing,
        window: Window::default(),
        accounts: None,
    };
    let built = build(&evidence.journal, &request, &evidence.chart);
    if built.balances() {
        Status::Pass
    } else {
        Status::Fail(vec![format!(
            "the trial balance does not balance: {:?}",
            built.verdict
        )])
    }
}
