//! A trial balance as it was when it was first issued: the journal as recorded by its issue day, so a reissue shows what was issued.

use std::collections::BTreeSet;

use crate::journal_read::journal_reader::Journal;
use crate::ledger_read::historical_reader::as_recorded_by;
use crate::trial_balance::builder::build;
use crate::trial_balance::request::TrialBalanceRequest;
use crate::trial_balance::result::TrialBalanceResult;

pub fn as_issued(
    journal: &Journal,
    request: &TrialBalanceRequest,
    chart: &BTreeSet<String>,
    issued: &str,
) -> TrialBalanceResult {
    build(&as_recorded_by(journal, issued), request, chart)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::journal_read::journal_reader::from_rows;
    use crate::ledger_read::Window;
    use crate::trial_balance::request::Kind;
    use serde_json::json;

    #[test]
    fn a_reissued_trial_balance_leaves_out_what_was_recorded_after_it() {
        let entry = |id: &str, recorded: &str| {
            json!({"id": id, "status": "posted", "entry_date": "2026-01-10", "created_at": recorded,
                   "lines": [{"account_number": "1000", "debit": "1", "credit": "0"}, {"account_number": "4000", "debit": "0", "credit": "1"}]})
        };
        let journal = from_rows(
            "b",
            &[entry("a", "2026-01-10"), entry("late", "2026-03-01")],
        )
        .unwrap();
        let request = TrialBalanceRequest {
            kind: Kind::Closing,
            window: Window::default(),
            accounts: None,
        };
        let issued = as_issued(&journal, &request, &BTreeSet::new(), "2026-01-31");
        assert_eq!(
            issued.totals[""].0,
            vimbai_common::Money::parse("1").unwrap()
        );
    }
}
