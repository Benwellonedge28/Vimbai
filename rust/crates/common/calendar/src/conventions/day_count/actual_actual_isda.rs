//! Actual/Actual as ISDA counts it: the days in leap years over 366 and the others over 365.

use vimbai_common::temporal::CivilDate;

use super::convention::is_leap;
use super::YearFraction;
use crate::CalendarError;

pub(super) fn actual_actual_isda(
    from: CivilDate,
    to: CivilDate,
) -> Result<YearFraction, CalendarError> {
    let mut sum = YearFraction::new(0, 1);
    let mut start = from;
    while start.year() < to.year() {
        let next = CivilDate::new(start.year() + 1, 1, 1)?;
        sum = sum.plus(part(start, next));
        start = next;
    }
    Ok(sum.plus(part(start, to)))
}

fn part(from: CivilDate, to: CivilDate) -> YearFraction {
    let year = if is_leap(from.year()) { 366 } else { 365 };
    YearFraction::new(from.days_until(to), year)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::day;

    #[test]
    fn days_belong_to_their_own_year() {
        for (from, to, common, leap) in [
            ("2003-11-01", "2004-05-01", 61, 121),
            ("1999-02-01", "1999-07-01", 150, 0),
            ("1999-07-01", "2000-07-01", 184, 182),
            ("1999-07-30", "2000-01-30", 155, 29),
            ("2000-01-30", "2000-06-30", 0, 152),
            ("1999-11-30", "2000-04-30", 32, 120),
        ] {
            let sum = YearFraction::new(common, 365).plus(YearFraction::new(leap, 366));
            assert_eq!(actual_actual_isda(day(from), day(to)), Ok(sum), "{from}");
        }
        let long = actual_actual_isda(day("2001-01-01"), day("2009-01-01"));
        assert_eq!(long, Ok(YearFraction::new(8, 1)));
    }
}
