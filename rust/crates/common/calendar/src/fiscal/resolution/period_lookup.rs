//! The period a day is in.

use vimbai_common::temporal::CivilDate;

use crate::fiscal::{FiscalCalendar, FiscalPeriod, FiscalYear};
use crate::CalendarError;

impl FiscalCalendar {
    pub fn period_on(&self, day: CivilDate) -> Result<(FiscalYear, FiscalPeriod), CalendarError> {
        let year = self.year_on(day)?;
        let period = year
            .periods()
            .iter()
            .find(|one| one.days.contains(day))
            .copied();
        let period = period.ok_or_else(|| CalendarError::Unreadable(day.to_string()))?;
        Ok((year, period))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fiscal::patterns::MonthYear;
    use crate::fiscal::Pattern;
    use crate::tests::day;

    #[test]
    fn december_is_the_sixth_period_of_a_year_from_july() {
        let rule = MonthYear::starting(7, 1).expect("a rule");
        let calendar = FiscalCalendar::new(Pattern::Months(rule));
        let (year, period) = calendar.period_on(day("2026-12-27")).expect("a period");
        assert_eq!((year.name(), period.number), ("2027", 6));
    }
}
