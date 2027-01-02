//! Capitalising borrowing costs: only for the days of active preparation, leaving out approved suspensions and stopping
//! when the asset is ready. Only cost that can be supported is allocated.

use vimbai_common::{dates, Money};

/// Cost for the eligible days out of the period: (active days less suspended days) over period days.
pub fn capitalisable(
    period_cost: &Money,
    period_from: &str,
    period_until: &str,
    active_from: &str,
    ready_on: Option<&str>,
    suspended_days: i64,
) -> Result<Money, String> {
    let period_days =
        dates::days_between(period_until, period_from).ok_or("The period dates are not dates.")?;
    let start = if active_from > period_from {
        active_from
    } else {
        period_from
    };
    let end = match ready_on {
        Some(ready) if ready < period_until => ready,
        _ => period_until,
    };
    let active = dates::days_between(end, start)
        .ok_or("The activity dates are not dates.")?
        .max(0)
        - suspended_days;
    if period_days <= 0 || active < 0 {
        return Err("The eligible days do not fit inside the period.".into());
    }
    Ok(period_cost
        .times(&Money::from_i64(active))
        .over(&Money::from_i64(period_days))
        .round_half_up(6))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_active_days_are_capitalised() {
        let cost = Money::parse("300").unwrap();
        assert_eq!(
            capitalisable(&cost, "2027-01-01", "2027-01-31", "2027-01-01", None, 0).unwrap(),
            cost
        );
        assert_eq!(
            capitalisable(
                &cost,
                "2027-01-01",
                "2027-01-31",
                "2027-01-01",
                Some("2027-01-16"),
                5
            )
            .unwrap(),
            Money::parse("100").unwrap()
        );
    }
}
