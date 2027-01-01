//! Each match's evidence names rows that exist, at the editions read.

use crate::reconciliation::evidence::MatchEvidence;
use crate::reconciliation::matching::candidate::Row;

pub fn holds(evidence: &MatchEvidence, left: &[Row], right: &[Row]) -> bool {
    let found = |rows: &[Row], (id, edition): &(String, u64)| {
        rows.iter()
            .any(|row| &row.id == id && row.edition == *edition)
    };
    found(left, &evidence.left) && found(right, &evidence.right)
}
