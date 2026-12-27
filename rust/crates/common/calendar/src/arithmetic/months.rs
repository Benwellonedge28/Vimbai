//! So many months after a day.

use vimbai_common::errors::TemporalError;
use vimbai_common::temporal::CivilDate;

use super::MonthEnd;
use crate::civil::Month;
use crate::CalendarError;

/// Count from the day a thing started and not from the last answer: 31 January, 28 February and 28 March are not one a month apart.
pub fn plus_months(
    day: CivilDate,
    months: i64,
    month_end: MonthEnd,
) -> Result<CivilDate, CalendarError> {
    let from = Month::of(day)?;
    let to = from.plus(months)?;
    let last = to.last()?;
    if month_end == MonthEnd::Keep && day == from.last()? {
        return Ok(last);
    }
    if day.day() <= last.day() {
        return Ok(CivilDate::new(to.year(), to.number(), day.day())?);
    }
    match month_end {
        MonthEnd::Refuse => Err(TemporalError::InvalidDate.into()),
        MonthEnd::Last | MonthEnd::Keep => Ok(last),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::day;

    #[test]
    fn a_month_after_the_31st_is_what_the_caller_chose() {
        let after = |from: &str, months, rule| plus_months(day(from), months, rule);
        assert_eq!(
            after("2027-01-31", 1, MonthEnd::Last),
            Ok(day("2027-02-28"))
        );
        assert_eq!(
            after("2028-01-31", 1, MonthEnd::Keep),
            Ok(day("2028-02-29"))
        );
        assert_eq!(
            after("2027-02-28", 1, MonthEnd::Last),
            Ok(day("2027-03-28"))
        );
        assert_eq!(
            after("2027-02-28", 1, MonthEnd::Keep),
            Ok(day("2027-03-31"))
        );
        assert!(after("2027-01-31", 1, MonthEnd::Refuse).is_err());
        assert_eq!(
            after("2027-01-31", 2, MonthEnd::Refuse),
            Ok(day("2027-03-31"))
        );
        assert_eq!(
            after("2028-02-29", -12, MonthEnd::Last),
            Ok(day("2027-02-28"))
        );
        assert!(after("9999-12-01", 1, MonthEnd::Last).is_err());
    }
}
