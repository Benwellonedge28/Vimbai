//! Something that comes back, from its first day to its end.

use std::collections::BTreeSet;

use vimbai_common::temporal::{CivilDate, DatePeriod};

use super::Every;
use crate::arithmetic::MonthEnd;
use crate::CalendarError;

/// More than this at once is not something a person asked for.
const MOST: usize = 10_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ends {
    Never,
    /// This day can still be one.
    On(CivilDate),
    /// So many in all. One that is left out still counts, because it was one of them.
    After(u32),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Recurrence {
    first: CivilDate,
    every: Every,
    ends: Ends,
    left_out: BTreeSet<CivilDate>,
    as_well: BTreeSet<CivilDate>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Occurrence {
    pub day: CivilDate,
    /// Which one it is, from 1. A day that was added has no number.
    pub number: Option<i64>,
}

impl Recurrence {
    /// The first day has to be one of the days it comes back on.
    pub fn new(first: CivilDate, every: Every, ends: Ends) -> Result<Self, CalendarError> {
        if every.nth(first, 0) != Ok(first) {
            return Err(CalendarError::Definition(
                "the first day has to be one of the days it comes back on",
            ));
        }
        Ok(Self {
            first,
            every,
            ends,
            left_out: BTreeSet::new(),
            as_well: BTreeSet::new(),
        })
    }

    /// Not on this day.
    pub fn leave_out(&mut self, day: CivilDate) {
        self.left_out.insert(day);
    }

    /// On this day as well.
    pub fn add(&mut self, day: CivilDate) {
        self.as_well.insert(day);
    }

    /// The day with this number, from 0. Nothing after the end, or after the last year there is.
    fn nth(&self, number: i64) -> Result<Option<CivilDate>, CalendarError> {
        if matches!(self.ends, Ends::After(count) if number >= i64::from(count)) {
            return Ok(None);
        }
        // from here every step is a day or more, so a number this high is behind the last year
        if number > self.first.days_until(last_day()?) {
            return Ok(None);
        }
        let day = match self.every.nth(self.first, number) {
            Ok(day) => day,
            Err(CalendarError::Time(_)) if self.is_behind_the_last_year(number) => return Ok(None),
            Err(error) => return Err(error),
        };
        Ok(match self.ends {
            Ends::On(last) if day > last => None,
            _ => Some(day),
        })
    }

    /// A month that has no such day is a mistake to tell. The year 10000 is only the end.
    fn is_behind_the_last_year(&self, number: i64) -> bool {
        match self.every {
            Every::Months(months, MonthEnd::Refuse) => Every::Months(months, MonthEnd::Last)
                .nth(self.first, number)
                .is_err(),
            _ => true,
        }
    }

    /// The number of the first one on this day or after it.
    fn number_from(&self, day: CivilDate) -> Result<i64, CalendarError> {
        // the days only go up, so half of what is left can be put aside each time
        let (mut low, mut high) = (0, self.first.days_until(day).max(0) + 1);
        while low < high {
            let middle = low + (high - low) / 2;
            match self.nth(middle)? {
                Some(found) if found < day => low = middle + 1,
                _ => high = middle,
            }
        }
        Ok(low)
    }

    /// The next one after this day. Nothing when there is no more.
    pub fn after(&self, day: CivilDate) -> Result<Option<Occurrence>, CalendarError> {
        let Ok(from) = day.plus_days(1) else {
            return Ok(None);
        };
        let mut number = self.number_from(from)?;
        let mut found = self.nth(number)?;
        while found.is_some_and(|day| self.left_out.contains(&day)) {
            number += 1;
            found = self.nth(number)?;
        }
        let own = found.map(|day| Occurrence {
            day,
            number: Some(number + 1),
        });
        let added = self.as_well.range(from..).next().map(|day| Occurrence {
            day: *day,
            number: None,
        });
        Ok(match (own, added) {
            (Some(own), Some(added)) if added.day < own.day => Some(added),
            (own, added) => own.or(added),
        })
    }

    /// All of them in these days. The first and last day are both looked at.
    pub fn within(&self, days: DatePeriod) -> Result<Vec<Occurrence>, CalendarError> {
        let mut found = Vec::new();
        let mut number = self.number_from(days.first())?;
        while let Some(day) = self.nth(number)?.filter(|day| *day <= days.last()) {
            number += 1;
            if !self.left_out.contains(&day) {
                found.push(Occurrence {
                    day,
                    number: Some(number),
                });
            }
            if found.len() > MOST {
                return Err(CalendarError::Definition(
                    "at most 10000 days can be asked for at once",
                ));
            }
        }
        for day in self.as_well.range(days.first()..=days.last()) {
            if found.iter().all(|one| one.day != *day) {
                found.push(Occurrence {
                    day: *day,
                    number: None,
                });
            }
        }
        found.sort_by_key(|one| one.day);
        Ok(found)
    }
}

fn last_day() -> Result<CivilDate, CalendarError> {
    Ok(CivilDate::new(9999, 12, 31)?)
}

#[cfg(test)]
mod tests {
    use std::num::NonZeroU16;

    use super::*;
    use crate::business_days::WorkingWeek;
    use crate::civil::Weekday;
    use crate::holidays::rules::Which;
    use crate::tests::day;

    fn each(number: u16) -> NonZeroU16 {
        NonZeroU16::new(number).expect("above nothing")
    }

    fn rule(first: &str, every: Every, ends: Ends) -> Recurrence {
        Recurrence::new(day(first), every, ends).expect("a rule")
    }

    fn days(rule: &Recurrence, first: &str, last: &str) -> Vec<String> {
        let days = DatePeriod::new(day(first), day(last)).expect("days");
        let found = rule.within(days).expect("occurrences");
        found.iter().map(|one| one.day.to_string()).collect()
    }

    #[test]
    fn the_31st_comes_back_after_a_short_month() {
        let rent = rule(
            "2026-01-31",
            Every::Months(each(1), MonthEnd::Last),
            Ends::Never,
        );
        assert_eq!(
            days(&rent, "2026-01-01", "2026-05-31"),
            [
                "2026-01-31",
                "2026-02-28",
                "2026-03-31",
                "2026-04-30",
                "2026-05-31"
            ]
        );
        let next = rent.after(day("2026-02-28")).expect("a day").expect("one");
        assert_eq!((next.day, next.number), (day("2026-03-31"), Some(3)));
        // from the last day of a short month, the last day is kept only when that was chosen
        let kept = rule(
            "2026-02-28",
            Every::Months(each(1), MonthEnd::Keep),
            Ends::Never,
        );
        assert_eq!(days(&kept, "2026-03-01", "2026-03-31"), ["2026-03-31"]);
        let refused = rule(
            "2026-01-31",
            Every::Months(each(1), MonthEnd::Refuse),
            Ends::Never,
        );
        assert!(refused.after(day("2026-01-31")).is_err());
    }

    #[test]
    fn weeks_come_back_on_the_days_that_were_chosen() {
        use Weekday::{Friday, Monday, Wednesday};
        let on = |days: &[Weekday]| WorkingWeek::new(days).expect("days");
        // Wednesday, 6 January 2027
        let every_other = Every::Weeks(each(2), on(&[Monday, Wednesday, Friday]));
        let class = rule("2027-01-06", every_other, Ends::After(5));
        assert_eq!(
            days(&class, "2027-01-01", "2027-12-31"),
            [
                "2027-01-06",
                "2027-01-08",
                "2027-01-18",
                "2027-01-20",
                "2027-01-22"
            ]
        );
        assert_eq!(class.after(day("2027-01-22")), Ok(None));
        let monday = Every::Weeks(each(1), on(&[Monday]));
        assert!(Recurrence::new(day("2027-01-06"), monday, Ends::Never).is_err());
    }

    #[test]
    fn a_weekday_of_the_month_and_every_so_many_days() {
        let last_friday = Every::WeekdayOfMonth(each(1), Which::Last, Weekday::Friday);
        let pay = rule("2027-01-29", last_friday, Ends::On(day("2027-03-26")));
        assert_eq!(
            days(&pay, "2027-01-01", "2027-12-31"),
            ["2027-01-29", "2027-02-26", "2027-03-26"]
        );
        let ten = rule("2027-01-01", Every::Days(each(10)), Ends::Never);
        assert_eq!(
            days(&ten, "2027-01-12", "2027-02-01"),
            ["2027-01-21", "2027-01-31"]
        );
    }

    #[test]
    fn a_day_can_be_left_out_or_added() {
        let mut rent = rule(
            "2027-01-15",
            Every::Months(each(1), MonthEnd::Last),
            Ends::After(4),
        );
        rent.leave_out(day("2027-02-15"));
        rent.add(day("2027-02-20"));
        rent.add(day("2027-03-15"));
        // the one that was left out was still one of the four
        assert_eq!(
            days(&rent, "2027-01-01", "2027-12-31"),
            ["2027-01-15", "2027-02-20", "2027-03-15", "2027-04-15"]
        );
        let next = rent.after(day("2027-01-15")).expect("a day").expect("one");
        assert_eq!((next.day, next.number), (day("2027-02-20"), None));
    }

    #[test]
    fn it_stops_at_the_last_year_there_is() {
        let monthly = rule(
            "9999-11-30",
            Every::Months(each(1), MonthEnd::Last),
            Ends::Never,
        );
        assert_eq!(
            days(&monthly, "9999-01-01", "9999-12-31"),
            ["9999-11-30", "9999-12-30"]
        );
        assert_eq!(monthly.after(day("9999-12-30")), Ok(None));
        let refused = rule(
            "9999-10-31",
            Every::Months(each(2), MonthEnd::Refuse),
            Ends::Never,
        );
        assert_eq!(refused.after(day("9999-12-31")), Ok(None));
        assert_eq!(days(&refused, "9999-12-01", "9999-12-31"), ["9999-12-31"]);
        let daily = rule("0001-01-01", Every::Days(each(1)), Ends::Never);
        let next = daily.after(day("9999-12-30")).expect("a day").expect("one");
        assert_eq!(next.day, day("9999-12-31"));
        assert_eq!(daily.after(day("9999-12-31")), Ok(None));
        let all = DatePeriod::new(day("0001-01-01"), day("9999-12-31")).expect("days");
        assert!(daily.within(all).is_err());
    }
}
