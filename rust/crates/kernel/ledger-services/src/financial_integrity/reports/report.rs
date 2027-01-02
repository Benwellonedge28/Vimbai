//! A report bound to its run: the plan's edition, the cut, the outcomes and the grade earned. A pass rate is never a grade.

use crate::financial_integrity::result::IntegrityResult;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Report {
    pub id: String,
    pub book: String,
    pub cut: u64,
    pub edition: u64,
    pub result: IntegrityResult,
    /// The report this one reassesses, when it does.
    pub reassesses: Option<String>,
}
