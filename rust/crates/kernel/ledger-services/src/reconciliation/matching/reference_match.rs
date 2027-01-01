//! Partners by reference, compared without case or spaces, with the same amount in the same currency. One reference on several rows
//! stays a tie.

use crate::reconciliation::matching::candidate::Row;

pub fn normalised(reference: &str) -> String {
    reference
        .chars()
        .filter(|letter| !letter.is_whitespace())
        .flat_map(char::to_lowercase)
        .collect()
}

pub fn candidates<'a>(row: &Row, open: &[&'a Row]) -> Vec<&'a Row> {
    let wanted = normalised(&row.reference);
    if wanted.is_empty() {
        return Vec::new();
    }
    open.iter()
        .copied()
        .filter(|other| {
            normalised(&other.reference) == wanted
                && other.currency == row.currency
                && other.amount == row.amount
        })
        .collect()
}
