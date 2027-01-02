//! Who could act on a finding and what kind of act it would be. Naming it neither does it nor approves it.

use crate::financial_integrity::check_catalogue::Check;

pub fn owner(check: Check) -> (&'static str, &'static str) {
    match check {
        Check::HashIntegrity | Check::HistoryContinuity => {
            ("ledger", "investigate the stored history")
        }
        Check::CorrectionIntegrity
        | Check::JournalBalance
        | Check::AccountBalance
        | Check::TrialBalance => (
            "accounting",
            "review the entries and reverse any that are wrong",
        ),
        Check::ProjectionIntegrity => ("accounting", "rebuild the kept figures from the journal"),
        Check::PeriodIntegrity => ("accounting", "review entries recorded into a closed period"),
        _ => ("accounting", "review the records named"),
    }
}
