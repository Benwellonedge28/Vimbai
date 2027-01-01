//! A verification report: each check's answer and what limits it. It publishes nothing and approves nothing.

use crate::verification::limitations::reason;
use crate::verification::result::VerificationResult;

pub fn lines(result: &VerificationResult) -> Vec<String> {
    result
        .outcomes
        .iter()
        .map(|(check, outcome)| match reason(outcome) {
            Some(why) => format!("{check}: {why}"),
            None => format!("{check}: {outcome:?}"),
        })
        .collect()
}
