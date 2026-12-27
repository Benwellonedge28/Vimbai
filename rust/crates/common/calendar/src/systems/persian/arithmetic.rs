//! The Solar Hijri calendar of Iran by rule: eight leap years in every thirty-three.
//!
//! By law the year starts at the spring equinox as seen from Tehran. The rule gives the same day in the years that are answered here, and it
//! goes wrong in the year 1502.

use crate::systems::calendar_algorithm::CalendarAlgorithm;

pub(in crate::systems) struct Persian;

fn leap_days(year: i64) -> i64 {
    (8 * year + 21).div_euclid(33)
}

impl CalendarAlgorithm for Persian {
    fn first_day(&self, year: i64) -> i64 {
        -492_268 + 365 * (year - 1) + leap_days(year)
    }

    fn month_days(&self, year: i64, month: u8) -> u8 {
        match month {
            1..=6 => 31,
            7..=11 => 30,
            _ => 29 + u8::from(leap_days(year + 1) > leap_days(year)),
        }
    }

    fn years(&self) -> (i64, i64) {
        (1304, 1500)
    }
}
