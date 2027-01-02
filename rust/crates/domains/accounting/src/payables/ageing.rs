//! Ageing payables: what remains owed as of the cut, after adjustments that were verified and applied. A payment sent but
//! not applied does not reduce it, and the bill's own due date never changes.

use vimbai_common::{dates, Money};

pub fn category(as_of: &str, due: &str) -> Result<&'static str, String> {
    let days = dates::days_between(as_of, due).ok_or("A date could not be read.")?;
    Ok(match days {
        days if days < 0 => "not yet due",
        0..=30 => "overdue up to 30 days",
        _ => "overdue over 30 days",
    })
}

pub fn owed(
    original: &Money,
    applied_adjustments: &[Money],
    _unapplied_disbursements: &[Money],
) -> Money {
    applied_adjustments
        .iter()
        .fold(original.clone(), |left, adjustment| left.minus(adjustment))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_as_of_date_moves_the_category_not_the_due_date() {
        assert_eq!(category("2027-01-08", "2027-01-10").unwrap(), "not yet due");
        assert_eq!(
            category("2027-01-12", "2027-01-10").unwrap(),
            "overdue up to 30 days"
        );
        let money = |text: &str| Money::parse(text).unwrap();
        assert_eq!(
            owed(&money("100"), &[money("2")], &[money("50")]),
            money("98")
        );
    }
}
