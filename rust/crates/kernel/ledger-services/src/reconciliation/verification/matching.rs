//! A match is checked again against every open candidate: it stands only if it is still the only one.

use crate::reconciliation::matching::candidate::Row;
use crate::reconciliation::matching::{exact_amount_match, reference_match};
use crate::reconciliation::tolerance_policy::TolerancePolicy;

pub fn still_unique(row: &Row, open: &[&Row], policy: &TolerancePolicy) -> bool {
    let by_reference = reference_match::candidates(row, open);
    if !by_reference.is_empty() {
        return by_reference.len() == 1;
    }
    exact_amount_match::candidates(row, open, policy).len() == 1
}
