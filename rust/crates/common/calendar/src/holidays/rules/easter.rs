//! Holidays that follow Easter, such as Good Friday two days before it.

use vimbai_common::temporal::CivilDate;

use crate::CalendarError;

/// Easter Sunday is reckoned in two ways, and in most years they are on different days.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tradition {
    Western,
    Orthodox,
}

/// Both reckonings give days of the calendar used today, which began in 1582.
const FIRST_YEAR: u16 = 1583;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Easter {
    tradition: Tradition,
    days_after: i16,
}

impl Easter {
    /// So many days after Easter Sunday, or before it when it is below nothing.
    pub fn new(tradition: Tradition, days_after: i16) -> Result<Self, CalendarError> {
        // from the start of a year to its end, Easter is never further away than this
        if !(-80..=250).contains(&days_after) {
            return Err(CalendarError::Definition(
                "a holiday is at most 80 days before Easter and 250 after it",
            ));
        }
        Ok(Self {
            tradition,
            days_after,
        })
    }

    /// Nothing before 1583.
    pub fn day_in(self, year: u16) -> Result<Option<CivilDate>, CalendarError> {
        if year < FIRST_YEAR {
            return Ok(None);
        }
        let sunday = match self.tradition {
            Tradition::Western => western(year)?,
            Tradition::Orthodox => orthodox(year)?,
        };
        Ok(Some(sunday.plus_days(i64::from(self.days_after))?))
    }
}

fn days_after_21_march(year: u16, days: i64) -> Result<CivilDate, CalendarError> {
    Ok(CivilDate::new(year, 3, 21)?.plus_days(days)?)
}

/// The reckoning known as Meeus, Jones and Butcher's.
fn western(year: u16) -> Result<CivilDate, CalendarError> {
    let whole = i64::from(year);
    let golden = whole % 19;
    let (century, rest) = (whole / 100, whole % 100);
    let moon_correction = (century - (century + 8) / 25 + 1) / 3;
    // days from 21 March to the full moon
    let moon = (19 * golden + century - century / 4 - moon_correction + 15) % 30;
    let to_sunday = (32 + 2 * (century % 4) + 2 * (rest / 4) - moon - rest % 4) % 7;
    let too_late = (golden + 11 * moon + 22 * to_sunday) / 451;
    days_after_21_march(year, moon + to_sunday + 1 - 7 * too_late)
}

/// Meeus' reckoning in the Julian calendar, then moved by the days between the two calendars.
fn orthodox(year: u16) -> Result<CivilDate, CalendarError> {
    let whole = i64::from(year);
    let moon = (19 * (whole % 19) + 15) % 30;
    let to_sunday = (2 * (whole % 4) + 4 * (whole % 7) - moon + 34) % 7;
    let century = whole / 100;
    let between_calendars = century - century / 4 - 2;
    days_after_21_march(year, moon + to_sunday + 1 + between_calendars)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::civil::Weekday;
    use crate::tests::day;

    fn sunday(tradition: Tradition, year: u16) -> CivilDate {
        let rule = Easter::new(tradition, 0).expect("a rule");
        rule.day_in(year).expect("a year").expect("a day")
    }

    #[test]
    fn easter_is_on_the_days_it_was_and_will_be() {
        for (western, orthodox) in [
            ("2000-04-23", "2000-04-30"),
            ("2008-03-23", "2008-04-27"),
            ("2011-04-24", "2011-04-24"),
            ("2024-03-31", "2024-05-05"),
            ("2025-04-20", "2025-04-20"),
            ("2026-04-05", "2026-04-12"),
            ("2027-03-28", "2027-05-02"),
            ("2038-04-25", "2038-04-25"),
        ] {
            let year = day(western).year();
            assert_eq!(sunday(Tradition::Western, year), day(western));
            assert_eq!(sunday(Tradition::Orthodox, year), day(orthodox));
        }
        // the earliest it can be
        assert_eq!(sunday(Tradition::Western, 1818), day("1818-03-22"));
    }

    #[test]
    fn easter_is_always_a_sunday_and_the_western_one_between_22_march_and_25_april() {
        for year in 1583..=4099 {
            let western = sunday(Tradition::Western, year);
            assert_eq!(Weekday::of(western), Weekday::Sunday, "{year}");
            assert_eq!(
                Weekday::of(sunday(Tradition::Orthodox, year)),
                Weekday::Sunday
            );
            let place = (western.month(), western.day());
            assert!(((3, 22)..=(4, 25)).contains(&place), "{western}");
        }
    }

    #[test]
    fn good_friday_follows_easter_and_years_before_the_calendar_have_none() {
        let friday = Easter::new(Tradition::Western, -2).expect("a rule");
        assert_eq!(friday.day_in(2026), Ok(Some(day("2026-04-03"))));
        assert_eq!(friday.day_in(1582), Ok(None));
        assert!(Easter::new(Tradition::Western, -81).is_err());
    }
}
