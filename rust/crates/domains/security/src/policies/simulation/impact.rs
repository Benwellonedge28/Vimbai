//! Describe how the evaluator's outcome changes between two policy revisions.

use serde::Serialize;

use crate::evaluation::{DecisionOutcome, Verdict};

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Impact {
    Unchanged,
    NewlyPermitted,
    PermitRemoved,
    OtherChange,
    Indeterminate,
}

pub(super) fn classify(before: &DecisionOutcome, after: &DecisionOutcome) -> Impact {
    match (before.verdict, after.verdict) {
        (Verdict::Indeterminate, _) | (_, Verdict::Indeterminate) => Impact::Indeterminate,
        _ if before == after => Impact::Unchanged,
        (Verdict::Permit, _) if after.verdict != Verdict::Permit => Impact::PermitRemoved,
        (_, Verdict::Permit) if before.verdict != Verdict::Permit => Impact::NewlyPermitted,
        _ => Impact::OtherChange,
    }
}
