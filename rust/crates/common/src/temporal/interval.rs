//! From one date or moment to another.

use super::{CivilDate, Instant};
use crate::errors::TemporalError;
use crate::primitives::ranges::Interval;

/// From one moment up to but not including another, so that spans placed end to end count nothing twice.
pub fn span(from: Instant, to: Instant) -> Result<Interval<Instant>, TemporalError> {
    Interval::half_open(from, to).map_err(|_| TemporalError::InvalidInterval)
}

/// Whole days from the first to the last, **both included**, as people say "1 to 31 January". It has at least one day.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct DatePeriod {
    first: CivilDate,
    last: CivilDate,
}

impl DatePeriod {
    pub fn new(first: CivilDate, last: CivilDate) -> Result<Self, TemporalError> {
        if first > last {
            return Err(TemporalError::InvalidInterval);
        }
        Ok(DatePeriod { first, last })
    }

    /// The same days, given the day after the last. `None` when there are no days in between.
    pub fn before(first: CivilDate, end: CivilDate) -> Result<Option<Self>, TemporalError> {
        if first == end {
            return Ok(None);
        }
        Self::new(first, end.plus_days(-1)?).map(Some)
    }

    pub fn first(self) -> CivilDate {
        self.first
    }

    pub fn last(self) -> CivilDate {
        self.last
    }

    pub fn days(self) -> i64 {
        self.first.days_until(self.last) + 1
    }

    pub fn contains(self, date: CivilDate) -> bool {
        self.first <= date && date <= self.last
    }

    pub fn overlaps(self, other: Self) -> bool {
        self.first <= other.last && other.first <= self.last
    }

    /// Whether `next` starts the very day after this one ends, leaving nothing out and counting nothing twice.
    pub fn is_followed_by(self, next: Self) -> bool {
        self.last.days_until(next.first) == 1
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn date(month: u8, day: u8) -> CivilDate {
        CivilDate::new(2026, month, day).expect("a date")
    }

    fn period(first: CivilDate, last: CivilDate) -> DatePeriod {
        DatePeriod::new(first, last).expect("a period")
    }

    #[test]
    fn two_months_in_a_row_leave_no_day_out_and_share_none() {
        let january = period(date(1, 1), date(1, 31));
        let february = period(date(2, 1), date(2, 28));
        assert!(january.is_followed_by(february) && !january.overlaps(february));
        assert_eq!(january.days() + february.days(), 59);
        assert!(january.contains(date(1, 31)) && !january.contains(date(2, 1)));
        assert!(january.overlaps(period(date(1, 31), date(2, 5))));
        assert!(!january.is_followed_by(period(date(2, 2), date(2, 3))));
    }

    #[test]
    fn the_same_days_can_be_given_by_the_day_after() {
        let january = period(date(1, 1), date(1, 31));
        assert_eq!(
            DatePeriod::before(date(1, 1), date(2, 1)),
            Ok(Some(january))
        );
        assert_eq!(DatePeriod::before(date(1, 1), date(1, 1)), Ok(None));
        assert_eq!(period(date(1, 1), date(1, 1)).days(), 1);
    }

    #[test]
    fn an_end_before_the_start_is_refused() {
        let refused = TemporalError::InvalidInterval;
        assert_eq!(DatePeriod::new(date(2, 1), date(1, 1)), Err(refused));
        assert_eq!(DatePeriod::before(date(2, 1), date(1, 1)), Err(refused));
        let at = |seconds| Instant::from_unix_seconds(seconds).expect("in range");
        assert_eq!(span(at(2), at(1)), Err(refused));
        let first = span(at(1), at(2)).expect("a span");
        assert!(first.contains(&at(1)) && !first.contains(&at(2)));
    }
}
