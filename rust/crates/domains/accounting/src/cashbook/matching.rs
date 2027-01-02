//! Cash matching: a match needs a unique candidate backed by evidence. Two rows with the same day, reference and amount are
//! ambiguous; the first is not taken automatically.

pub use crate::reconciliation::matching::{find, Outcome};

pub struct Row<'a> {
    pub id: &'a str,
    pub day: &'a str,
    pub reference: &'a str,
    pub amount: &'a str,
    pub unique_attachment: bool,
}

/// Rows that agree on day, reference and amount are candidates; only a unique attachment settles which.
pub fn candidates<'a>(rows: &[Row<'a>], day: &str, reference: &str, amount: &str) -> Outcome<'a> {
    let matching: Vec<&Row> = rows
        .iter()
        .filter(|row| row.day == day && row.reference == reference && row.amount == amount)
        .collect();
    let attached: Vec<(&str, bool)> = matching
        .iter()
        .map(|row| (row.id, row.unique_attachment))
        .collect();
    match find(&attached) {
        Outcome::Unpaired if matching.len() > 1 => {
            Outcome::Ambiguous(matching.iter().map(|row| row.id).collect())
        }
        other => other,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn two_identical_rows_stay_ambiguous() {
        let rows = [
            Row {
                id: "s1",
                day: "2027-01-12",
                reference: "INV9",
                amount: "20.00",
                unique_attachment: false,
            },
            Row {
                id: "s2",
                day: "2027-01-12",
                reference: "INV9",
                amount: "20.00",
                unique_attachment: false,
            },
        ];
        assert_eq!(
            candidates(&rows, "2027-01-12", "INV9", "20.00"),
            Outcome::Ambiguous(vec!["s1", "s2"])
        );
    }
}
