//! The checks there are, the edition of the rules, and which are mandatory for each grade. A check added in a later edition does not
//! make an earlier run pass or fail.

use crate::foundation::results::Grade;

pub const EDITION: u64 = 1;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Check {
    ScopeIntegrity,
    JournalStructure,
    RecordCompleteness,
    DuplicateIdentity,
    ReferenceIntegrity,
    CurrencyIntegrity,
    JournalBalance,
    HashIntegrity,
    HistoryContinuity,
    CorrectionIntegrity,
    PeriodIntegrity,
    AccountBalance,
    TrialBalance,
    ProjectionIntegrity,
}

impl Check {
    pub const ALL: [Check; 14] = [
        Check::ScopeIntegrity,
        Check::JournalStructure,
        Check::RecordCompleteness,
        Check::DuplicateIdentity,
        Check::ReferenceIntegrity,
        Check::CurrencyIntegrity,
        Check::JournalBalance,
        Check::HashIntegrity,
        Check::HistoryContinuity,
        Check::CorrectionIntegrity,
        Check::PeriodIntegrity,
        Check::AccountBalance,
        Check::TrialBalance,
        Check::ProjectionIntegrity,
    ];

    pub fn word(self) -> &'static str {
        match self {
            Check::ScopeIntegrity => "scope_integrity",
            Check::JournalStructure => "journal_structure",
            Check::RecordCompleteness => "record_completeness",
            Check::DuplicateIdentity => "duplicate_identity",
            Check::ReferenceIntegrity => "reference_integrity",
            Check::CurrencyIntegrity => "currency_integrity",
            Check::JournalBalance => "journal_balance",
            Check::HashIntegrity => "hash_integrity",
            Check::HistoryContinuity => "history_continuity",
            Check::CorrectionIntegrity => "correction_integrity",
            Check::PeriodIntegrity => "period_integrity",
            Check::AccountBalance => "account_balance",
            Check::TrialBalance => "trial_balance",
            Check::ProjectionIntegrity => "projection_integrity",
        }
    }

    pub fn of(word: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|check| check.word() == word)
    }

    /// The checks that must have passed before this one means anything.
    pub fn needs(self) -> &'static [Check] {
        match self {
            Check::JournalBalance => &[Check::JournalStructure],
            Check::HistoryContinuity => &[Check::HashIntegrity],
            Check::AccountBalance => &[Check::ReferenceIntegrity, Check::JournalBalance],
            Check::TrialBalance => &[Check::ReferenceIntegrity, Check::JournalBalance],
            Check::ProjectionIntegrity => &[Check::JournalBalance],
            _ => &[Check::ScopeIntegrity],
        }
    }
}

/// The checks that must pass, over complete evidence, for a grade.
pub fn mandatory(grade: Grade) -> Vec<Check> {
    match grade {
        Grade::Unknown | Grade::Partial => Vec::new(),
        Grade::Complete => vec![
            Check::ScopeIntegrity,
            Check::JournalStructure,
            Check::RecordCompleteness,
            Check::ReferenceIntegrity,
            Check::JournalBalance,
            Check::TrialBalance,
        ],
        Grade::Verified => Check::ALL
            .into_iter()
            .filter(|check| *check != Check::ProjectionIntegrity)
            .collect(),
    }
}
