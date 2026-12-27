//! The same period a year earlier.

use vimbai_common::temporal::DatePeriod;

use crate::fiscal::{FiscalCalendar, FiscalPeriod, FiscalYear, Length};
use crate::CalendarError;

impl FiscalCalendar {
    /// Nothing when either year is not a full one, because then its periods do not match.
    pub fn period_a_year_before(
        &self,
        year: &FiscalYear,
        period: FiscalPeriod,
    ) -> Result<Option<DatePeriod>, CalendarError> {
        let before = self.year_before(year)?;
        let same = year.length() == Length::Full
            && before.length() == Length::Full
            && before.periods().len() == year.periods().len();
        let found = before.periods().get(period.number.saturating_sub(1));
        Ok(found.filter(|_| same).map(|one| one.days))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fiscal::patterns::MonthYear;
    use crate::fiscal::{DaysBetween, Pattern, Transition};
    use crate::tests::day;

    #[test]
    fn a_short_year_is_compared_with_nothing() {
        let mut calendar = FiscalCalendar::new(Pattern::CALENDAR);
        let july = Transition {
            from: day("2027-07-01"),
            pattern: Pattern::Months(MonthYear::starting(7, 1).expect("a rule")),
            between: DaysBetween::ShortYear,
        };
        calendar.change(july).expect("changed");
        let before = |on: &str| {
            let (year, period) = calendar.period_on(day(on)).expect("a period");
            let found = calendar
                .period_a_year_before(&year, period)
                .expect("an answer");
            found.map(|days| days.first())
        };
        assert_eq!(before("2026-02-10"), Some(day("2025-02-01")));
        assert_eq!(before("2027-02-10"), None);
        assert_eq!(before("2027-08-10"), None);
        assert_eq!(before("2028-08-10"), Some(day("2027-08-01")));
    }
}
