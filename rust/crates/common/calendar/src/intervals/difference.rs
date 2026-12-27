//! The days of a period that none of the others has.

use vimbai_common::temporal::DatePeriod;

/// In order, and never two that touch. Nothing is left when the others cover it, also when they do so together.
pub fn left_of(days: DatePeriod, others: &[DatePeriod]) -> Vec<DatePeriod> {
    let mut others = others.to_vec();
    others.sort_by_key(|one| one.first());
    let mut left = Vec::new();
    let mut from = days.first();
    for one in others {
        if one.last() < from {
            continue;
        }
        if one.first() > days.last() {
            break;
        }
        if let Ok(before) = one.first().plus_days(-1) {
            left.extend(DatePeriod::new(from, before).ok());
        }
        match one.last().plus_days(1) {
            Ok(next) if next <= days.last() => from = next,
            _ => return left,
        }
    }
    left.extend(DatePeriod::new(from, days.last()).ok());
    left
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::day;

    fn period(first: &str, last: &str) -> DatePeriod {
        DatePeriod::new(day(first), day(last)).expect("a period")
    }

    #[test]
    fn what_others_cover_is_taken_out() {
        let year = period("2026-01-01", "2026-12-31");
        let left = left_of(
            year,
            &[
                period("2026-06-01", "2026-06-30"),
                period("2025-12-01", "2026-01-31"),
                period("2026-06-15", "2026-07-14"),
                period("2027-01-01", "2027-01-31"),
            ],
        );
        assert_eq!(
            left,
            [
                period("2026-02-01", "2026-05-31"),
                period("2026-07-15", "2026-12-31")
            ]
        );
        assert_eq!(left_of(year, &[]), [year]);
        let halves = [
            period("2026-07-01", "2027-06-30"),
            period("2026-01-01", "2026-06-30"),
        ];
        assert!(left_of(year, &halves).is_empty());
        let first_and_last = period("0001-01-01", "9999-12-31");
        assert!(left_of(first_and_last, &[first_and_last]).is_empty());
    }
}
