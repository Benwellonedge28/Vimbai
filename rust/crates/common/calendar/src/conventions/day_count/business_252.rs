//! Working days in a year of 252, as contracts in Brazil count.

use vimbai_common::temporal::{CivilDate, DatePeriod};

use super::YearFraction;
use crate::business_days::WorkingDays;
use crate::CalendarError;

/// The first day counts when it is a working day, and the last does not.
pub fn business_252(
    from: CivilDate,
    to: CivilDate,
    calendar: &dyn WorkingDays,
) -> Result<YearFraction, CalendarError> {
    if from == to {
        return Ok(YearFraction::new(0, 252));
    }
    let days = DatePeriod::new(from, to.plus_days(-1)?)?;
    Ok(YearFraction::new(calendar.working_days_in(days)?, 252))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::business_days::{BusinessCalendar, WorkingWeek};
    use crate::civil::Weekday;
    use crate::tests::day;

    #[test]
    fn only_working_days_are_counted() {
        let week = WorkingWeek::new(&Weekday::ALL[..5]).expect("a week");
        let calendar = BusinessCalendar::new(week);
        let count = |from: &str, to: &str| business_252(day(from), day(to), &calendar);
        // Friday 1 January 2027 to Friday 8 January
        let week = count("2027-01-01", "2027-01-08");
        assert_eq!(week, Ok(YearFraction::new(5, 252)));
        assert_eq!(
            count("2027-01-01", "2027-01-01"),
            Ok(YearFraction::new(0, 252))
        );
        assert!(count("2027-01-08", "2027-01-01").is_err());
    }
}
