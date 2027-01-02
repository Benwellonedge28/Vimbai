//! Accrual schedules: the recognition slices that fall due come from the approved coverage. An interim estimate stays
//! provisional and is never labelled posted.

use vimbai_common::Money;

#[derive(Debug, PartialEq, Eq)]
pub struct Slice {
    pub period: String,
    pub amount: Money,
    pub provisional: bool,
}

pub fn slices(total: &Money, periods: &[&str], estimate: bool) -> Vec<Slice> {
    let count = Money::from_i64(periods.len() as i64);
    periods
        .iter()
        .map(|period| Slice {
            period: (*period).to_owned(),
            amount: total.over(&count).round_half_up(6),
            provisional: estimate,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_estimate_stays_provisional() {
        let due = slices(
            &Money::parse("120").unwrap(),
            &["2027-01", "2027-02", "2027-03"],
            true,
        );
        assert_eq!(due[0].amount, Money::parse("40").unwrap());
        assert!(due.iter().all(|slice| slice.provisional));
    }
}
