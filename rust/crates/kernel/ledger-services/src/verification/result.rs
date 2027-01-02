//! Each check's answer, and a grade set only by the mandatory ones.

use std::collections::BTreeMap;

use crate::foundation::results::Grade;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Outcome {
    Pass,
    Fail(String),
    NotRun(String),
    Unavailable(String),
    Withheld,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VerificationResult {
    pub outcomes: BTreeMap<String, Outcome>,
    pub grade: Grade,
}
