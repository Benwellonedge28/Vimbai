//! Every line's currency is the Book's own (no code) or a three-letter code. Amounts in two currencies are never compared as numbers.

use crate::financial_integrity::check_status::Status;
use crate::financial_integrity::checks::lines;
use crate::financial_integrity::evidence::Evidence;

fn well_formed(code: &str) -> bool {
    code.is_empty() || (code.len() == 3 && code.chars().all(|letter| letter.is_ascii_uppercase()))
}

pub fn check(evidence: &Evidence) -> Status {
    Status::of_problems(
        lines(evidence)
            .filter(|(_, line)| !well_formed(&line.currency))
            .map(|(entry, line)| {
                format!(
                    "entry {entry} line {} has currency {:?}",
                    line.ordinal, line.currency
                )
            })
            .collect(),
    )
}
