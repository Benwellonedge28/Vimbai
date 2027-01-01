//! A run asked for: the scope, the cut the evidence is read at, the checks wanted and the grade hoped for. The mandatory checks for
//! that grade are always added.

use std::collections::BTreeSet;

use crate::financial_integrity::check_catalogue::{mandatory, Check};
use crate::financial_integrity::check_scope::CheckScope;
use crate::foundation::results::Grade;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IntegrityRequest {
    pub scope: CheckScope,
    pub cut: u64,
    pub checks: BTreeSet<Check>,
    pub grade: Grade,
}

impl IntegrityRequest {
    pub fn new(scope: CheckScope, cut: u64, wanted: &[Check], grade: Grade) -> Self {
        let mut checks: BTreeSet<Check> = wanted.iter().copied().collect();
        checks.extend(mandatory(grade));
        Self {
            scope,
            cut,
            checks,
            grade,
        }
    }

    /// Every check, for the highest grade.
    pub fn everything(book: &str, cut: u64) -> Self {
        Self::new(CheckScope::whole(book), cut, &Check::ALL, Grade::Verified)
    }
}
