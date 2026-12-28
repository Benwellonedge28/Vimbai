//! A year by its name.

use vimbai_common::temporal::{read_date, CivilDate};

use crate::civil::Month;
use crate::fiscal::{FiscalCalendar, FiscalYear};
use crate::CalendarError;

impl FiscalCalendar {
    /// Reads `2027`, or `2027-03` or `2027-03-05` for the year that ends then. What two years are called is refused.
    pub fn year_named(&self, said: &str) -> Result<FiscalYear, CalendarError> {
        let unreadable = || CalendarError::Unreadable(said.to_owned());
        let digits = said.bytes().all(|one| one.is_ascii_digit());
        let (first, last) = match said.len() {
            4 if digits => {
                let year = said.parse().map_err(|_| unreadable())?;
                // a year of weeks called after this one may end a few days into January
                let end = CivilDate::new(year, 12, 31)?;
                (CivilDate::new(year, 1, 1)?, end.plus_days(6).unwrap_or(end))
            }
            7 => {
                let month = Month::read(said)?;
                (month.first(), month.last()?)
            }
            10 => {
                let day = read_date(said).map_err(|_| unreadable())?;
                (day, day)
            }
            _ => return Err(unreadable()),
        };
        let mut found = Vec::new();
        let mut next = Some(self.year_on(first)?);
        while let Some(year) = next.filter(|year| year.days().first() <= last) {
            next = self.year_after(&year).ok();
            let ends = year.days().last();
            let meant = if digits {
                said.parse() == Ok(year.number)
            } else {
                (first..=last).contains(&ends)
            };
            if meant {
                found.push(year);
            }
        }
        match found.len() {
            0 => Err(unreadable()),
            1 => Ok(found.remove(0)),
            _ => Err(CalendarError::Ambiguous {
                said: said.to_owned(),
                meant: found.iter().map(|one| one.name().to_owned()).collect(),
            }),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::civil::Weekday;
    use crate::fiscal::patterns::{Ends, MonthYear, WeekYear, Weeks};
    use crate::fiscal::{DaysBetween, Pattern, Transition};
    use crate::tests::day;

    #[test]
    fn a_year_is_found_by_its_name() {
        let april = Pattern::Months(MonthYear::starting(4, 1).expect("a rule"));
        let mut calendar = FiscalCalendar::new(april);
        let january = Transition {
            from: day("2027-01-01"),
            pattern: Pattern::CALENDAR,
            between: DaysBetween::ShortYear,
        };
        calendar.change(january).expect("changed");
        for name in ["2025", "2026-03", "2026-12", "2027", "9999"] {
            assert_eq!(calendar.year_named(name).expect("a year").name(), name);
        }
        assert_eq!(calendar.year_named("2025-03"), calendar.year_named("2025"));
        let both = calendar.year_named("2026").expect_err("two years");
        assert_eq!(both.to_string(), "2026 can mean 2026-03 or 2026-12");
        for wrong in ["26", "2026-05", "next", "0000", ""] {
            assert!(calendar.year_named(wrong).is_err(), "{wrong}");
        }
    }

    #[test]
    fn a_year_of_weeks_is_found_by_the_month_it_ends_with() {
        let rule = WeekYear::ending(
            12,
            Weekday::Saturday,
            Ends::NearestMonthEnd,
            Weeks::Thirteen,
            13,
        );
        let calendar = FiscalCalendar::new(Pattern::Weeks(rule.expect("a rule")));
        for number in 2000..2060 {
            let year = calendar.year_named(&number.to_string()).expect("a year");
            assert_eq!(year.name(), number.to_string());
        }
        // it ends on 2 January 2027 and is still the year 2026
        assert_eq!(
            calendar.year_named("2026").expect("a year").days().last(),
            day("2027-01-02")
        );
    }
}
