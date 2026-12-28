//! Quarters of a financial year.

use vimbai_common::temporal::DatePeriod;

use super::FiscalYear;
use crate::CalendarError;

impl FiscalYear {
    /// Three periods each. A short or long year has fewer or more of them, and the last may be shorter. A year of thirteen periods has
    /// none, because thirteen cannot be shared by four; it answers nothing.
    pub fn quarters(&self) -> Result<Vec<DatePeriod>, CalendarError> {
        if self.periods().len() == 13 && self.periods().iter().all(|one| one.days.days() % 7 == 0) {
            return Ok(Vec::new());
        }
        let three = self.periods().chunks(3);
        three
            .filter_map(|some| Some((some.first()?, some.last()?)))
            .map(|(first, last)| Ok(DatePeriod::new(first.days.first(), last.days.last())?))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use crate::civil::Weekday;
    use crate::fiscal::patterns::{Ends, MonthYear, WeekYear, Weeks};
    use crate::fiscal::{FiscalCalendar, Pattern};
    use crate::tests::day;

    #[test]
    fn a_year_from_july_has_its_own_quarters() {
        let rule = MonthYear::starting(7, 1).expect("a rule");
        let calendar = FiscalCalendar::new(Pattern::Months(rule));
        let year = calendar.year_on(day("2026-12-27")).expect("a year");
        let quarters = year.quarters().expect("quarters");
        let firsts: Vec<String> = quarters.iter().map(|one| one.first().to_string()).collect();
        assert_eq!(
            firsts,
            ["2026-07-01", "2026-10-01", "2027-01-01", "2027-04-01"]
        );
        assert_eq!(quarters[3].last(), day("2027-06-30"));
    }

    #[test]
    fn thirteen_periods_have_no_quarters() {
        let rule = WeekYear::ending(12, Weekday::Sunday, Ends::LastInMonth, Weeks::Thirteen, 13);
        let calendar = FiscalCalendar::new(Pattern::Weeks(rule.expect("a rule")));
        let year = calendar.year_on(day("2026-05-05")).expect("a year");
        assert_eq!(year.quarters(), Ok(Vec::new()));
    }
}
