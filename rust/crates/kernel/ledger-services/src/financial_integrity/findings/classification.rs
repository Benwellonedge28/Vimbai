//! What kind of finding a rule produces: about the money, the records or the history. It says nothing of materiality or intent.

use crate::financial_integrity::check_catalogue::Check;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Classification {
    Money,
    Records,
    History,
}

impl Classification {
    pub fn of(check: Check) -> Self {
        match check {
            Check::JournalBalance
            | Check::AccountBalance
            | Check::TrialBalance
            | Check::ProjectionIntegrity => Self::Money,
            Check::HashIntegrity
            | Check::HistoryContinuity
            | Check::CorrectionIntegrity
            | Check::PeriodIntegrity => Self::History,
            _ => Self::Records,
        }
    }
}
