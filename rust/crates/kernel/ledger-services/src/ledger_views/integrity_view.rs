//! The checks a run made, each with its outcome.

use crate::financial_integrity::result::IntegrityResult;

pub fn outcomes(result: &IntegrityResult) -> Vec<(&'static str, &'static str)> {
    result
        .outcomes
        .iter()
        .map(|(check, status)| (check.word(), status.word()))
        .collect()
}
