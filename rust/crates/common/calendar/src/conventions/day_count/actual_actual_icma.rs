//! Actual/Actual as ICMA counts it: every period between two payments is the same part of a year.
//!
//! A shorter or longer first or last period is measured against the periods there would have been.

use vimbai_common::temporal::CivilDate;

use super::YearFraction;
use crate::arithmetic::{plus_months, MonthEnd};
use crate::CalendarError;

pub(super) fn actual_actual_icma(
    from: CivilDate,
    to: CivilDate,
    pays_on: CivilDate,
    months: u8,
) -> Result<YearFraction, CalendarError> {
    if months == 0 || 12 % months != 0 {
        return Err(CalendarError::Definition(
            "interest is paid every 1, 2, 3, 4, 6 or 12 months",
        ));
    }
    let step = i64::from(months);
    let payment = |number: i64| plus_months(pays_on, number * step, MonthEnd::Keep);
    // a payment on the first day or before it
    let between = (i64::from(from.year()) - i64::from(pays_on.year())) * 12
        + i64::from(from.month())
        - i64::from(pays_on.month());
    let mut number = between.div_euclid(step) + 1;
    while payment(number)? > from {
        number -= 1;
    }
    let mut sum = YearFraction::new(0, 1);
    let mut start = payment(number)?;
    while start < to {
        number += 1;
        let end = payment(number)?;
        let inside = start.max(from).days_until(end.min(to));
        let whole = start.days_until(end);
        sum = sum.plus(YearFraction::new(inside * step, whole * 12));
        start = end;
    }
    Ok(sum)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::day;

    #[test]
    fn every_period_is_the_same_part_of_a_year() {
        let count = |from: &str, to: &str, pays: &str, months| {
            actual_actual_icma(day(from), day(to), day(pays), months)
        };
        let part = |above, below| Ok(YearFraction::new(above, below));
        // a regular half year
        assert_eq!(
            count("2003-11-01", "2004-05-01", "2003-11-01", 6),
            part(1, 2)
        );
        // a short first period: 150 of the 365 days from 1 July to 1 July
        assert_eq!(
            count("1999-02-01", "1999-07-01", "1999-07-01", 12),
            part(150, 365)
        );
        // a long first period: 153 of 184 days and then a whole half year
        let long = YearFraction::new(1, 2).plus(YearFraction::new(153, 368));
        assert_eq!(count("2002-08-15", "2003-07-15", "2003-07-15", 6), Ok(long));
        // a short last period: 152 of the 182 days from 30 January to 30 July
        assert_eq!(
            count("2000-01-30", "2000-06-30", "2000-01-30", 6),
            part(152, 364)
        );
        // a long last period, from one end of a month to another
        let last = YearFraction::new(1, 4).plus(YearFraction::new(61, 368));
        assert_eq!(count("1999-11-30", "2000-04-30", "1999-11-30", 3), Ok(last));
        for months in [0, 5, 24] {
            assert!(count("2003-11-01", "2004-05-01", "2003-11-01", months).is_err());
        }
    }
}
