//! Years of whole weeks, as shops use them.

use vimbai_common::temporal::DatePeriod;

use super::Weeks;
use crate::civil::{Month, Weekday};
use crate::CalendarError;

/// Which day a year of weeks ends on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ends {
    /// The last such weekday in the month.
    LastInMonth,
    /// The one closest to the end of the month, which may be a few days into the next.
    NearestMonthEnd,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WeekYear {
    month: u8,
    weekday: Weekday,
    ends: Ends,
    weeks: Weeks,
    extra_week_in: usize,
}

impl WeekYear {
    /// `month` is the month the year ends with. `extra_week_in` is the period, counted from 1, that has the 53rd week when there is one.
    pub fn ending(
        month: u8,
        weekday: Weekday,
        ends: Ends,
        weeks: Weeks,
        extra_week_in: usize,
    ) -> Result<Self, CalendarError> {
        if !(1..=12).contains(&month) {
            return Err(CalendarError::Definition(
                "the month has to be from 1 to 12",
            ));
        }
        if !(1..=weeks.of_periods().len()).contains(&extra_week_in) {
            return Err(CalendarError::Definition(
                "the 53rd week has to belong to one of the periods",
            ));
        }
        Ok(Self {
            month,
            weekday,
            ends,
            weeks,
            extra_week_in,
        })
    }

    fn end(self, number: u16) -> Result<vimbai_common::temporal::CivilDate, CalendarError> {
        let last = Month::new(number, self.month)?.last()?;
        let back = self.weekday.days_to(Weekday::of(last));
        let days = match self.ends {
            Ends::NearestMonthEnd if back > 3 => 7 - back,
            _ => -back,
        };
        Ok(last.plus_days(days)?)
    }

    pub(crate) fn year(self, number: u16) -> Result<DatePeriod, CalendarError> {
        let before = self.end(number.saturating_sub(1))?;
        Ok(DatePeriod::new(before.plus_days(1)?, self.end(number)?)?)
    }

    pub(crate) fn periods(self, days: DatePeriod) -> Result<Vec<DatePeriod>, CalendarError> {
        let mut periods = Vec::new();
        let mut first = days.first();
        let long = days.days() / 7 == 53;
        for (place, weeks) in self.weeks.of_periods().iter().cycle().enumerate() {
            let extra = i64::from(long && place + 1 == self.extra_week_in);
            let last = first.plus_days((weeks + extra) * 7 - 1)?.min(days.last());
            periods.push(DatePeriod::new(first, last)?);
            if last == days.last() {
                break;
            }
            first = last.plus_days(1)?;
        }
        Ok(periods)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::day;

    fn shop(ends: Ends, month: u8, weeks: Weeks, extra: usize) -> WeekYear {
        WeekYear::ending(month, Weekday::Saturday, ends, weeks, extra).expect("a rule")
    }

    #[test]
    fn a_year_of_weeks_ends_where_the_rule_says() {
        // the retail year in the United States: the Saturday nearest the end of January
        let retail = shop(Ends::NearestMonthEnd, 1, Weeks::FourFiveFour, 12);
        for (number, first, last, weeks) in [
            (2024, "2023-01-29", "2024-02-03", 53),
            (2025, "2024-02-04", "2025-02-01", 52),
            (2026, "2025-02-02", "2026-01-31", 52),
        ] {
            let year = retail.year(number).expect("a year");
            assert_eq!((year.first(), year.last()), (day(first), day(last)));
            assert_eq!(year.days(), weeks * 7);
        }
        let last = shop(Ends::LastInMonth, 9, Weeks::FourFourFive, 12);
        assert_eq!(last.year(2023).expect("a year").last(), day("2023-09-30"));
        assert_eq!(last.year(2024).expect("a year").last(), day("2024-09-28"));
    }

    #[test]
    fn years_of_weeks_follow_each_other_and_their_periods_fill_them() {
        for ends in [Ends::LastInMonth, Ends::NearestMonthEnd] {
            for weeks in [
                Weeks::FourFourFive,
                Weeks::FourFiveFour,
                Weeks::FiveFourFour,
                Weeks::Thirteen,
            ] {
                let rule = shop(ends, 12, weeks, 3);
                let mut before = rule.year(1999).expect("a year");
                for number in 2000..2100 {
                    let year = rule.year(number).expect("a year");
                    assert!(before.is_followed_by(year), "{number}");
                    assert!([364, 371].contains(&year.days()), "{number}");
                    let periods = rule.periods(year).expect("periods");
                    assert_eq!(periods.len(), weeks.of_periods().len());
                    assert_eq!(periods[0].first(), year.first());
                    assert!(periods.windows(2).all(|two| two[0].is_followed_by(two[1])));
                    let third = weeks.of_periods()[2] * 7 + (year.days() - 364);
                    assert_eq!(periods[2].days(), third, "{number}");
                    before = year;
                }
            }
        }
    }

    #[test]
    fn a_rule_that_makes_no_years_is_refused() {
        let made = |month, extra| {
            WeekYear::ending(
                month,
                Weekday::Friday,
                Ends::LastInMonth,
                Weeks::Thirteen,
                extra,
            )
        };
        assert!(made(0, 1).is_err() && made(13, 1).is_err());
        assert!(made(6, 0).is_err() && made(6, 14).is_err() && made(6, 13).is_ok());
    }
}
