//! The days two periods both have.

use vimbai_common::temporal::DatePeriod;

/// Nothing when they have none.
pub fn shared(one: DatePeriod, other: DatePeriod) -> Option<DatePeriod> {
    let first = one.first().max(other.first());
    let last = one.last().min(other.last());
    DatePeriod::new(first, last).ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::day;

    #[test]
    fn two_periods_share_the_days_that_are_in_both() {
        let period =
            |first: &str, last: &str| DatePeriod::new(day(first), day(last)).expect("a period");
        let may = period("2026-05-01", "2026-05-31");
        let shared_with = |first, last| shared(may, period(first, last));
        assert_eq!(
            shared_with("2026-05-15", "2026-06-14"),
            Some(period("2026-05-15", "2026-05-31"))
        );
        assert_eq!(
            shared_with("2026-05-31", "2026-06-14"),
            Some(period("2026-05-31", "2026-05-31"))
        );
        assert_eq!(shared_with("2026-06-01", "2026-06-14"), None);
    }
}
