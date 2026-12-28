//! A holiday on a day of another calendar, such as 1 Shawwal or 1 Meskerem.

use vimbai_common::temporal::CivilDate;

use crate::systems::CalendarSystem;
use crate::CalendarError;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CalendarDay {
    system: CalendarSystem,
    month: u8,
    day: u8,
    days_after: i16,
}

/// Further than this from the named day it is another holiday.
const FURTHEST: i16 = 60;

impl CalendarDay {
    pub fn new(
        system: CalendarSystem,
        month: u8,
        day: u8,
        days_after: i16,
    ) -> Result<Self, CalendarError> {
        if !(1..=system.months()).contains(&month) || !(1..=31).contains(&day) {
            return Err(CalendarError::Definition("this calendar has no such day"));
        }
        // the day has to exist in some year. The first years of a calendar are enough, because leap years come back within 19 years
        let (first, last) = system.years();
        if (first..=last.min(first + 40)).all(|year| system.day(year, month, day).is_none()) {
            return Err(CalendarError::Definition("this calendar has no such day"));
        }
        if days_after.abs() > FURTHEST {
            return Err(CalendarError::Definition(
                "a holiday is at most 60 days away from the day it follows",
            ));
        }
        Ok(Self {
            system,
            month,
            day,
            days_after,
        })
    }

    pub fn system(&self) -> CalendarSystem {
        self.system
    }

    /// None, one or two days: a year of the moon is shorter than the common year.
    pub fn days_in(&self, year: u16) -> Result<Vec<CivilDate>, CalendarError> {
        let mut found = Vec::new();
        for near in year.saturating_sub(1).max(1)..=year.saturating_add(1).min(9999) {
            for day in self.system.days_in(near, self.month, self.day) {
                match day.plus_days(self.days_after.into()) {
                    Ok(day) if day.year() == year => found.push(day),
                    _ => {}
                }
            }
        }
        Ok(found)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_holiday_follows_the_other_calendar() {
        let days = |system, month, day, after, year| {
            let rule = CalendarDay::new(system, month, day, after).expect("a rule");
            let days = rule.days_in(year).expect("days").into_iter();
            days.map(|one| one.to_string()).collect::<Vec<_>>()
        };
        // Enkutatash, the Ethiopian new year, a day later after a leap year
        assert_eq!(
            days(CalendarSystem::Ethiopian, 1, 1, 0, 2026),
            ["2026-09-11"]
        );
        assert_eq!(
            days(CalendarSystem::Ethiopian, 1, 1, 0, 2027),
            ["2027-09-12"]
        );
        // the first and the second day after Ramadan
        assert_eq!(
            days(CalendarSystem::UmmAlQura, 10, 1, 1, 2027),
            ["2027-03-10"]
        );
        // twice in one year, and once pushed into the next year
        assert_eq!(days(CalendarSystem::Islamic, 10, 1, 0, 2033).len(), 2);
        assert_eq!(
            days(CalendarSystem::Julian, 12, 19, 1, 2027),
            ["2027-01-02"]
        );
        assert_eq!(days(CalendarSystem::Buddhist, 1, 1, 0, 1900).len(), 0);
    }

    #[test]
    fn a_day_no_year_has_is_refused() {
        for (month, day, after) in [(13, 7, 0), (0, 1, 0), (14, 1, 0), (1, 31, 0), (1, 1, 61)] {
            assert!(CalendarDay::new(CalendarSystem::Ethiopian, month, day, after).is_err());
        }
        assert!(CalendarDay::new(CalendarSystem::Ethiopian, 13, 6, 0).is_ok());
        assert!(CalendarDay::new(CalendarSystem::Hebrew, 6, 30, 0).is_ok());
    }
}
