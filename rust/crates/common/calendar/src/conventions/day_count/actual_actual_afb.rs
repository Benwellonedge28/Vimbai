//! Actual/Actual as the French banks count it: whole years back from the end, and the rest over 365 or 366.

use vimbai_common::temporal::CivilDate;

use super::convention::is_leap;
use super::YearFraction;
use crate::CalendarError;

pub(super) fn actual_actual_afb(
    from: CivilDate,
    to: CivilDate,
) -> Result<YearFraction, CalendarError> {
    let mut years = 0;
    let mut end = to;
    while end.year() > from.year() {
        let earlier = year_before(to, years + 1)?;
        if earlier < from {
            break;
        }
        end = earlier;
        years += 1;
    }
    // a 29 February counts when it is one of the days, and the last day is not
    let leap = [from.year(), end.year()].into_iter().any(|year| {
        is_leap(year) && CivilDate::new(year, 2, 29).is_ok_and(|day| from <= day && day < end)
    });
    let rest = YearFraction::new(from.days_until(end), if leap { 366 } else { 365 });
    Ok(YearFraction::new(i64::from(years), 1).plus(rest))
}

/// The end of February goes back to the end of February.
fn year_before(day: CivilDate, years: u16) -> Result<CivilDate, CalendarError> {
    let year = day.year() - years;
    let ends_february = day.month() == 2 && day.day() == if is_leap(day.year()) { 29 } else { 28 };
    let date = match ends_february {
        true => {
            if is_leap(year) {
                29
            } else {
                28
            }
        }
        false => day.day(),
    };
    Ok(CivilDate::new(year, day.month(), date)?)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::day;

    #[test]
    fn whole_years_are_counted_back_from_the_end() {
        for (from, to, years, days, year) in [
            ("2003-11-01", "2004-05-01", 0, 182, 366),
            ("1999-02-01", "1999-07-01", 0, 150, 365),
            ("1999-07-01", "2000-07-01", 1, 0, 365),
            ("2002-08-15", "2003-07-15", 0, 334, 365),
            ("1999-07-30", "2000-01-30", 0, 184, 365),
            ("1999-11-30", "2000-04-30", 0, 152, 366),
            ("2000-02-29", "2004-02-29", 4, 0, 365),
            ("2003-02-28", "2004-02-29", 1, 0, 365),
            ("2003-02-27", "2004-02-29", 1, 1, 365),
        ] {
            let sum = YearFraction::new(years, 1).plus(YearFraction::new(days, year));
            assert_eq!(
                actual_actual_afb(day(from), day(to)),
                Ok(sum),
                "{from} {to}"
            );
        }
    }
}
