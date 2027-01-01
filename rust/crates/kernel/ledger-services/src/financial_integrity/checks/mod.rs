//! The checks themselves, each a function of the evidence. When a check cannot run it says so; another check is never run in its
//! place.

pub mod account_balance;
pub mod correction_integrity;
pub mod currency_integrity;
pub mod duplicate_identity;
pub mod hash_integrity;
pub mod history_continuity;
pub mod journal_balance;
pub mod journal_structure;
pub mod period_integrity;
pub mod projection_integrity;
pub mod record_completeness;
pub mod reference_integrity;
pub mod scope_integrity;
pub mod trial_balance;

use crate::financial_integrity::check_catalogue::Check;
use crate::financial_integrity::check_status::Status;
use crate::financial_integrity::evidence::Evidence;

pub fn run(check: Check, evidence: &Evidence) -> Status {
    match check {
        Check::ScopeIntegrity => scope_integrity::check(evidence),
        Check::JournalStructure => journal_structure::check(evidence),
        Check::RecordCompleteness => record_completeness::check(evidence),
        Check::DuplicateIdentity => duplicate_identity::check(evidence),
        Check::ReferenceIntegrity => reference_integrity::check(evidence),
        Check::CurrencyIntegrity => currency_integrity::check(evidence),
        Check::JournalBalance => journal_balance::check(evidence),
        Check::HashIntegrity => hash_integrity::check(evidence),
        Check::HistoryContinuity => history_continuity::check(evidence),
        Check::CorrectionIntegrity => correction_integrity::check(evidence),
        Check::PeriodIntegrity => period_integrity::check(evidence),
        Check::AccountBalance => account_balance::check(evidence),
        Check::TrialBalance => trial_balance::check(evidence),
        Check::ProjectionIntegrity => projection_integrity::check(evidence),
    }
}

/// Each posted line as (entry, account, currency, debit, credit).
pub(crate) fn lines(
    evidence: &Evidence,
) -> impl Iterator<Item = (&str, &crate::journal_read::LineRecord)> {
    evidence.journal.posted.iter().flat_map(|entry| {
        entry
            .lines
            .iter()
            .map(move |line| (entry.reference.id.as_str(), line))
    })
}
