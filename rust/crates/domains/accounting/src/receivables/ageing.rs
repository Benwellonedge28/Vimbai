//! Ageing receivables: open amounts are bucketed at an explicit as-of date and in one currency. Not yet due and missing a
//! due date are separate buckets.

use vimbai_common::{dates, Money};

pub fn bucket(as_of: &str, due: Option<&str>, edges: &[i64]) -> Result<String, String> {
    let Some(due) = due else {
        return Ok("no due date".into());
    };
    let overdue = dates::days_between(as_of, due).ok_or("A date could not be read.")?;
    if overdue <= 0 {
        return Ok("not due".into());
    }
    let label = edges.iter().find(|edge| overdue <= **edge).map_or_else(
        || format!("over {}", edges.last().copied().unwrap_or(0)),
        |edge| format!("up to {edge}"),
    );
    Ok(label)
}

pub fn total_in(rows: &[(&str, Money)], currency: &str) -> Money {
    rows.iter()
        .filter(|(row_currency, _)| *row_currency == currency)
        .fold(Money::zero(), |sum, (_, amount)| sum.plus(amount))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_due_dates_are_their_own_bucket() {
        assert_eq!(
            bucket("2027-01-31", None, &[30, 60]).unwrap(),
            "no due date"
        );
        assert_eq!(
            bucket("2027-01-31", Some("2027-02-10"), &[30, 60]).unwrap(),
            "not due"
        );
        assert_eq!(
            bucket("2027-01-31", Some("2027-01-11"), &[30, 60]).unwrap(),
            "up to 30"
        );
        assert_eq!(
            bucket("2027-01-31", Some("2026-10-01"), &[30, 60]).unwrap(),
            "over 60"
        );
        assert_eq!(
            total_in(
                &[
                    ("USD", Money::parse("5").unwrap()),
                    ("ZAR", Money::parse("9").unwrap())
                ],
                "USD"
            ),
            Money::parse("5").unwrap()
        );
    }
}
