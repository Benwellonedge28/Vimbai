//! Twelve months of 30 days and a short one of 5, or 6 before a leap year of the Julian calendar.

use crate::systems::calendar_algorithm::CalendarAlgorithm;

pub(in crate::systems) struct Coptic;

/// The months of the old calendar of Alexandria, which the Ethiopian calendar has as well.
pub(in crate::systems) fn alexandrian_month_days(year: i64, month: u8) -> u8 {
    match month {
        13 => 5 + u8::from(year.rem_euclid(4) == 3),
        _ => 30,
    }
}

impl CalendarAlgorithm for Coptic {
    fn first_day(&self, year: i64) -> i64 {
        -615_558 + 365 * (year - 1) + year.div_euclid(4)
    }

    fn month_days(&self, year: i64, month: u8) -> u8 {
        alexandrian_month_days(year, month)
    }

    fn months(&self) -> u8 {
        13
    }

    fn years(&self) -> (i64, i64) {
        (1, 9715)
    }
}
