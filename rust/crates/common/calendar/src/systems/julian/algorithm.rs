//! A leap year every four years, without exception. Some churches still keep it, and Europe did until 1582 or later.

use crate::systems::calendar_algorithm::CalendarAlgorithm;

pub(in crate::systems) struct Julian;

impl CalendarAlgorithm for Julian {
    fn first_day(&self, year: i64) -> i64 {
        // 1 January of the year 1 was 30 December of the year before it in the common calendar
        -719_164 + 365 * (year - 1) + (year - 1).div_euclid(4)
    }

    fn month_days(&self, year: i64, month: u8) -> u8 {
        match month {
            2 => 28 + u8::from(year % 4 == 0),
            4 | 6 | 9 | 11 => 30,
            _ => 31,
        }
    }

    fn years(&self) -> (i64, i64) {
        (1, 9999)
    }
}
