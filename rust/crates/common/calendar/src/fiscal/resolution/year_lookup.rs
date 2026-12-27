//! A year by its name.

use vimbai_common::temporal::CivilDate;

use crate::civil::Month;
use crate::fiscal::{FiscalCalendar, FiscalYear};
use crate::CalendarError;

impl FiscalCalendar {
    /// Reads `2027`, or `2027-03` for the year whose last month that is. `2027` is refused when two years end in it.
    pub fn year_named(&self, said: &str) -> Result<FiscalYear, CalendarError> {
        let unreadable = || CalendarError::Unreadable(said.to_owned());
        if said.len() == 7 {
            let last = Month::read(said)?;
            let year = self
                .year_on(last.last()?)
                .or_else(|_| self.year_on(last.first()))?;
            // a year of weeks can end some days before the month does
            return [Some(year.clone()), self.year_before(&year).ok()]
                .into_iter()
                .flatten()
                .find(|one| Month::of(one.days().last()) == Ok(last))
                .ok_or_else(unreadable);
        }
        if said.len() != 4 || !said.bytes().all(|one| one.is_ascii_digit()) {
            return Err(unreadable());
        }
        let number: u16 = said.parse().map_err(|_| unreadable())?;
        let mut found = Vec::new();
        let mut year = self.year_on(CivilDate::new(number, 1, 1)?)?;
        // a year of weeks called after this one may start a few days into January
        while year.number <= number {
            let next = self.year_after(&year).ok();
            if year.number == number {
                found.push(year);
            }
            match next {
                Some(next) => year = next,
                None => break,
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
