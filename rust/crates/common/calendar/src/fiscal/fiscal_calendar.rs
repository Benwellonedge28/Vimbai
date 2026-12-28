//! The financial years of one organisation, with every change of the rule.

use vimbai_common::temporal::{CivilDate, DatePeriod};

use super::{DaysBetween, FiscalPeriod, FiscalYear, Length, Pattern, Transition};
use crate::civil::Month;
use crate::CalendarError;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FiscalCalendar {
    first: Pattern,
    changes: Vec<Transition>,
}

/// A year before it is known what it is called.
#[derive(Clone, Copy)]
struct Found {
    number: u16,
    days: DatePeriod,
    length: Length,
    pattern: Pattern,
}

impl FiscalCalendar {
    pub fn new(pattern: Pattern) -> Self {
        Self {
            first: pattern,
            changes: Vec::new(),
        }
    }

    /// The rule that holds now, after every change.
    pub fn pattern(&self) -> Pattern {
        self.changes.last().map_or(self.first, |last| last.pattern)
    }

    pub fn changes(&self) -> &[Transition] {
        &self.changes
    }

    /// Years before the change stay as they were.
    pub fn change(&mut self, to: Transition) -> Result<(), CalendarError> {
        if to.pattern.year_on(to.from)?.1.first() != to.from {
            return Err(CalendarError::Definition(
                "the new years have to begin on a day a year of the new rule starts",
            ));
        }
        if self.changes.last().is_some_and(|last| last.from >= to.from) {
            return Err(CalendarError::Definition(
                "a change has to come after the change before it",
            ));
        }
        let cut = self.found(to.from.plus_days(-1)?)?;
        if to.between == DaysBetween::JoinYearBefore && cut.days.last() >= to.from {
            // the days can only be joined to a year of the same rule
            let whole_before = self
                .changes
                .last()
                .is_none_or(|last| last.from < cut.days.first());
            if !whole_before {
                return Err(CalendarError::Definition(
                    "there is no year before these days that they could belong to",
                ));
            }
        }
        self.changes.push(to);
        Ok(())
    }

    /// The year a day is in.
    pub fn year_on(&self, day: CivilDate) -> Result<FiscalYear, CalendarError> {
        let found = self.found(day)?;
        self.named(found)
    }

    pub fn year_after(&self, year: &FiscalYear) -> Result<FiscalYear, CalendarError> {
        self.year_on(year.days.last().plus_days(1)?)
    }

    pub fn year_before(&self, year: &FiscalYear) -> Result<FiscalYear, CalendarError> {
        self.year_on(year.days.first().plus_days(-1)?)
    }

    /// The rule on a day, and the change that ends it.
    fn rule_on(&self, day: CivilDate) -> (Pattern, Option<Transition>) {
        let past = self.changes.partition_point(|change| change.from <= day);
        let pattern = match past {
            0 => self.first,
            some => self.changes[some - 1].pattern,
        };
        (pattern, self.changes.get(past).copied())
    }

    fn found(&self, day: CivilDate) -> Result<Found, CalendarError> {
        let (pattern, end) = self.rule_on(day);
        let (number, days) = pattern.year_on(day)?;
        let full = Found {
            number,
            days,
            length: Length::Full,
            pattern,
        };
        let Some(end) = end else {
            return Ok(full);
        };
        let last = end.from.plus_days(-1)?;
        let joined = end.between == DaysBetween::JoinYearBefore;
        if days.last() > last {
            let first = if joined {
                pattern.year_on(days.first().plus_days(-1)?)?.1.first()
            } else {
                days.first()
            };
            return Ok(Found {
                number: last.year(),
                days: DatePeriod::new(first, last)?,
                length: if joined { Length::Long } else { Length::Short },
                pattern,
            });
        }
        // the year before the cut one takes its days in
        if joined
            && days.last() < last
            && pattern.year_on(days.last().plus_days(1)?)?.1.last() > last
        {
            return Ok(Found {
                number: last.year(),
                days: DatePeriod::new(days.first(), last)?,
                length: Length::Long,
                pattern,
            });
        }
        Ok(full)
    }

    /// Two years can end in the same calendar year when the rule changed. Then both are called after their last month as well, and after their last day when they end in the same month.
    fn named(&self, found: Found) -> Result<FiscalYear, CalendarError> {
        // before the year 1 and after 9999 there is no other year
        let beside: Vec<Found> = [
            found.days.first().plus_days(-1),
            found.days.last().plus_days(1),
        ]
        .into_iter()
        .filter_map(|day| self.found(day.ok()?).ok())
        .filter(|other| other.number == found.number)
        .collect();
        let last = found.days.last();
        let month = Month::of(last)?;
        let name = if beside.is_empty() {
            format!("{:04}", found.number)
        } else if beside
            .iter()
            .any(|other| Month::of(other.days.last()) == Ok(month))
        {
            last.to_string()
        } else {
            month.to_string()
        };
        let periods = found.pattern.periods(found.days)?;
        Ok(FiscalYear {
            name,
            number: found.number,
            days: found.days,
            length: found.length,
            periods: (1..)
                .zip(periods)
                .map(|(number, days)| FiscalPeriod { number, days })
                .collect(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fiscal::patterns::MonthYear;
    use crate::tests::day;

    fn from(month: u8, first: u8) -> Pattern {
        Pattern::Months(MonthYear::starting(month, first).expect("a rule"))
    }

    fn years(calendar: &FiscalCalendar, on: &str, count: usize) -> Vec<String> {
        let mut year = calendar.year_on(day(on)).expect("a year");
        let mut all = Vec::new();
        for _ in 0..count {
            let days = year.days();
            all.push(format!("{} {} {}", year.name(), days.first(), days.last()));
            let next = calendar.year_after(&year).expect("a year");
            assert!(days.is_followed_by(next.days()));
            assert_eq!(calendar.year_before(&next), Ok(year));
            // every day of the year is in the same year
            for one in 0..days.days() {
                let inside = days.first().plus_days(one).expect("a day");
                assert_eq!(calendar.year_on(inside).expect("a year").days(), days);
            }
            year = next;
        }
        all
    }

    #[test]
    fn a_year_may_start_on_any_day_every_month_has() {
        assert_eq!(
            years(&FiscalCalendar::new(Pattern::CALENDAR), "2026-05-05", 1),
            ["2026 2026-01-01 2026-12-31"]
        );
        assert_eq!(
            years(&FiscalCalendar::new(from(7, 1)), "2026-12-27", 2),
            ["2027 2026-07-01 2027-06-30", "2028 2027-07-01 2028-06-30"]
        );
        assert_eq!(
            years(&FiscalCalendar::new(from(3, 1)), "2027-03-01", 1),
            ["2028 2027-03-01 2028-02-29"]
        );
        let british = FiscalCalendar::new(from(4, 6));
        assert_eq!(
            years(&british, "2026-04-05", 1),
            ["2026 2025-04-06 2026-04-05"]
        );
        let periods = british.year_on(day("2026-04-06")).expect("a year").periods;
        assert_eq!(periods.len(), 12);
        assert_eq!(
            periods[9].days,
            DatePeriod::new(day("2027-01-06"), day("2027-02-05")).expect("days")
        );
    }

    #[test]
    fn a_year_may_start_on_a_day_some_months_do_not_have() {
        let october = FiscalCalendar::new(from(10, 31));
        assert_eq!(
            years(&october, "2027-10-30", 1),
            ["2027 2026-10-31 2027-10-30"]
        );
        let year = october.year_named("2027").expect("a year");
        let starts: Vec<String> = year
            .periods()
            .iter()
            .map(|one| one.days.first().to_string())
            .collect();
        assert_eq!(starts.len(), 12);
        assert_eq!(
            starts[..6],
            [
                "2026-10-31",
                "2026-11-30",
                "2026-12-31",
                "2027-01-31",
                "2027-02-28",
                "2027-03-31"
            ]
        );
        // 29 February is the 28th in a year without it
        assert_eq!(
            years(&FiscalCalendar::new(from(2, 29)), "2027-06-01", 3),
            [
                "2028 2027-02-28 2028-02-28",
                "2029 2028-02-29 2029-02-27",
                "2030 2029-02-28 2030-02-27"
            ]
        );
        for (month, day) in [(2, 30), (4, 31), (13, 1), (0, 1), (1, 0), (1, 32)] {
            assert!(MonthYear::starting(month, day).is_err(), "{month} {day}");
        }
    }

    #[test]
    fn every_day_of_the_calendar_can_start_a_year() {
        for month in 1..=12 {
            for day in 1..=31 {
                let Ok(rule) = MonthYear::starting(month, day) else {
                    continue;
                };
                let calendar = FiscalCalendar::new(Pattern::Months(rule));
                let mut year = calendar.year_named("2026").expect("a year");
                for _ in 0..5 {
                    assert_eq!(year.periods().len(), 12, "{month} {day}");
                    assert!([365, 366].contains(&year.days().days()), "{month} {day}");
                    let next = calendar.year_after(&year).expect("a year");
                    assert!(year.days().is_followed_by(next.days()));
                    assert_eq!(calendar.year_named(next.name()).as_ref(), Ok(&next));
                    year = next;
                }
            }
        }
    }

    #[test]
    fn two_years_that_end_in_one_month_are_called_after_their_day() {
        let mut calendar = FiscalCalendar::new(from(3, 6));
        let change = Transition {
            from: day("2027-03-21"),
            pattern: from(3, 21),
            between: DaysBetween::ShortYear,
        };
        calendar.change(change).expect("changed");
        assert_eq!(
            years(&calendar, "2026-03-06", 3),
            [
                "2027-03-05 2026-03-06 2027-03-05",
                "2027-03-20 2027-03-06 2027-03-20",
                "2028 2027-03-21 2028-03-20"
            ]
        );
        for name in ["2027-03-05", "2027-03-20"] {
            assert_eq!(calendar.year_named(name).expect("a year").name(), name);
        }
        for both in ["2027", "2027-03"] {
            let error = calendar.year_named(both).expect_err("two years");
            assert_eq!(
                error.to_string(),
                format!("{both} can mean 2027-03-05 or 2027-03-20")
            );
        }
        assert!(calendar.year_named("2027-03-06").is_err());
    }

    #[test]
    fn a_change_leaves_a_short_year_of_its_own() {
        let mut calendar = FiscalCalendar::new(Pattern::CALENDAR);
        let july = Transition {
            from: day("2027-07-01"),
            pattern: from(7, 1),
            between: DaysBetween::ShortYear,
        };
        calendar.change(july).expect("changed");
        assert_eq!(
            years(&calendar, "2026-02-01", 3),
            [
                "2026 2026-01-01 2026-12-31",
                "2027 2027-01-01 2027-06-30",
                "2028 2027-07-01 2028-06-30"
            ]
        );
        let short = calendar.year_on(day("2027-03-03")).expect("a year");
        assert_eq!((short.length(), short.periods().len()), (Length::Short, 6));
        assert_eq!(short.quarters().map(|all| all.len()), Ok(2));
    }

    #[test]
    fn a_change_can_make_the_year_before_longer() {
        let mut calendar = FiscalCalendar::new(from(4, 1));
        let january = Transition {
            from: day("2028-01-01"),
            pattern: Pattern::CALENDAR,
            between: DaysBetween::JoinYearBefore,
        };
        calendar.change(january).expect("changed");
        assert_eq!(
            years(&calendar, "2026-03-31", 3),
            [
                "2026 2025-04-01 2026-03-31",
                "2027 2026-04-01 2027-12-31",
                "2028 2028-01-01 2028-12-31"
            ]
        );
        let long = calendar.year_on(day("2026-04-01")).expect("a year");
        assert_eq!((long.length(), long.periods().len()), (Length::Long, 21));
        assert_eq!(calendar.year_on(day("2027-12-31")), Ok(long));
    }

    #[test]
    fn two_years_that_end_in_one_calendar_year_are_called_after_their_month_too() {
        let mut calendar = FiscalCalendar::new(from(4, 1));
        let january = Transition {
            from: day("2027-01-01"),
            pattern: Pattern::CALENDAR,
            between: DaysBetween::ShortYear,
        };
        calendar.change(january).expect("changed");
        assert_eq!(
            years(&calendar, "2025-03-31", 4),
            [
                "2025 2024-04-01 2025-03-31",
                "2026-03 2025-04-01 2026-03-31",
                "2026-12 2026-04-01 2026-12-31",
                "2027 2027-01-01 2027-12-31"
            ]
        );
    }

    #[test]
    fn a_change_that_makes_no_sense_is_refused() {
        let mut calendar = FiscalCalendar::new(Pattern::CALENDAR);
        let change = |on: &str, pattern, between| Transition {
            from: day(on),
            pattern,
            between,
        };
        let short = DaysBetween::ShortYear;
        let join = DaysBetween::JoinYearBefore;
        assert!(calendar
            .change(change("2027-08-01", from(7, 1), short))
            .is_err());
        calendar
            .change(change("2027-07-01", from(7, 1), short))
            .expect("changed");
        assert!(calendar
            .change(change("2027-07-01", from(7, 1), short))
            .is_err());
        assert!(calendar
            .change(change("2027-01-01", Pattern::CALENDAR, short))
            .is_err());
        // the first year by the new rule is cut already, and there is none before it to join
        assert!(calendar
            .change(change("2028-04-01", from(4, 1), join))
            .is_err());
        calendar
            .change(change("2028-04-01", from(4, 1), short))
            .expect("changed");
        assert_eq!(calendar.changes().len(), 2);
        assert_eq!(calendar.pattern(), from(4, 1));
        // changed exactly where a year ends, there are no days between
        let mut same = FiscalCalendar::new(from(7, 1));
        same.change(change("2028-07-01", from(7, 1), join))
            .expect("changed");
        assert_eq!(
            years(&same, "2028-06-30", 1),
            ["2028 2027-07-01 2028-06-30"]
        );
    }

    #[test]
    fn the_first_and_last_years_there_are() {
        let calendar = FiscalCalendar::new(Pattern::CALENDAR);
        for date in ["0001-01-01", "9999-12-31"] {
            assert_eq!(
                calendar.year_on(day(date)).expect("a year").periods().len(),
                12
            );
        }
        assert!(FiscalCalendar::new(from(7, 1))
            .year_on(day("9999-12-31"))
            .is_err());
    }
}
