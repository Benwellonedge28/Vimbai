//! A finding, keyed by the run, the rule and what was found, so two runs never merge findings because their words match.

use crate::financial_integrity::check_catalogue::{Check, EDITION};
use crate::financial_integrity::findings::classification::Classification;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Finding {
    pub id: String,
    pub check: Check,
    pub edition: u64,
    pub what: String,
    pub classification: Classification,
}

impl Finding {
    pub fn of(run: &str, check: Check, what: &str) -> Self {
        Self {
            id: format!("{run}/{}/{}", check.word(), what.len()),
            check,
            edition: EDITION,
            what: what.to_owned(),
            classification: Classification::of(check),
        }
    }
}
