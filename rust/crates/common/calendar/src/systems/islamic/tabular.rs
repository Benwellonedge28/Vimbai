//! The Islamic calendar by rule: eleven leap years in every thirty.
//!
//! In life a month begins when the new moon is seen, so a day worked out here can be a day or two away from the day that is kept.

use crate::systems::calendar_algorithm::CalendarAlgorithm;

pub(in crate::systems) struct Tabular;

impl CalendarAlgorithm for Tabular {
    fn first_day(&self, year: i64) -> i64 {
        // counted from Friday 16 July 622 in the Julian calendar
        -492_148 + 354 * (year - 1) + (3 + 11 * year).div_euclid(30)
    }

    fn month_days(&self, year: i64, month: u8) -> u8 {
        let leap = (14 + 11 * year).rem_euclid(30) < 11;
        match month {
            12 => 29 + u8::from(leap),
            _ => 29 + month % 2,
        }
    }

    fn years(&self) -> (i64, i64) {
        (1, 9665)
    }
}
