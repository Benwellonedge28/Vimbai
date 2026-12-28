//! Several calendars together, such as two banks that both have to be open.

use vimbai_common::temporal::CivilDate;

use super::WorkingDays;
use crate::CalendarError;

pub enum JointCalendar<'a> {
    /// A day counts when everybody works.
    AllOpen(Vec<&'a dyn WorkingDays>),
    /// A day counts when somebody works.
    AnyOpen(Vec<&'a dyn WorkingDays>),
}

impl WorkingDays for JointCalendar<'_> {
    fn is_working(&self, day: CivilDate) -> Result<bool, CalendarError> {
        let (calendars, all) = match self {
            Self::AllOpen(calendars) => (calendars, true),
            Self::AnyOpen(calendars) => (calendars, false),
        };
        if calendars.is_empty() {
            return Err(CalendarError::Definition("no calendar was given"));
        }
        for one in calendars {
            if one.is_working(day)? != all {
                return Ok(!all);
            }
        }
        Ok(all)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::business_days::{BusinessCalendar, WorkingWeek};
    use crate::civil::Weekday;
    use crate::tests::day;

    #[test]
    fn two_banks_are_open_together_or_one_of_them() {
        let week = |from: usize, days: usize| {
            let days: Vec<_> = Weekday::ALL
                .into_iter()
                .cycle()
                .skip(from)
                .take(days)
                .collect();
            BusinessCalendar::new(WorkingWeek::new(&days).expect("a week"))
        };
        // Monday to Friday, and Sunday to Thursday
        let (london, cairo) = (week(0, 5), week(6, 5));
        let all = JointCalendar::AllOpen(vec![&london, &cairo]);
        let any = JointCalendar::AnyOpen(vec![&london, &cairo]);
        // 1 January 2027 is a Friday
        assert_eq!(all.on_or_after(day("2027-01-01")), Ok(day("2027-01-04")));
        assert_eq!(any.on_or_after(day("2027-01-01")), Ok(day("2027-01-01")));
        assert_eq!(any.on_or_after(day("2027-01-02")), Ok(day("2027-01-03")));
        assert!(JointCalendar::AllOpen(vec![])
            .is_working(day("2027-01-04"))
            .is_err());
    }
}
