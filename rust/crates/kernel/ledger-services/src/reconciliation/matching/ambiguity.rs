//! A row with more than one possible partner, all of them kept for a person to choose. The first in order is not chosen for them.

use crate::reconciliation::matching::candidate::Row;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ambiguity {
    pub row: String,
    pub candidates: Vec<String>,
    pub found_by: &'static str,
}

impl Ambiguity {
    pub fn of(row: &Row, candidates: &[&Row], found_by: &'static str) -> Self {
        let mut ids: Vec<String> = candidates.iter().map(|other| other.id.clone()).collect();
        ids.sort();
        Self {
            row: row.id.clone(),
            candidates: ids,
            found_by,
        }
    }
}
