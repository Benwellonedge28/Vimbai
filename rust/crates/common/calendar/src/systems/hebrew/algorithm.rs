//! Months of the moon in years of the sun.
//!
//! Months are numbered from Tishri, when the year starts. Adar I has the number 6 in every year and exists only in a leap year, so that a month
//! keeps its number.

use super::is_leap;
use crate::systems::calendar_algorithm::CalendarAlgorithm;

pub(in crate::systems) struct Hebrew;

/// Days from the beginning to the new moon that starts a year, put off when it falls on a day that cannot start one.
fn new_moon(year: i64) -> i64 {
    let months = (235 * year - 234).div_euclid(19);
    let parts = 12_084 + 13_753 * months;
    let day = 29 * months + parts.div_euclid(25_920);
    day + i64::from((3 * (day + 1)).rem_euclid(7) < 3)
}

impl CalendarAlgorithm for Hebrew {
    fn first_day(&self, year: i64) -> i64 {
        let (before, own, after) = (new_moon(year - 1), new_moon(year), new_moon(year + 1));
        // no year may be 356 or 382 days long
        let put_off = if after - own == 356 {
            2
        } else {
            i64::from(own - before == 382)
        };
        -2_092_590 + own + put_off
    }

    fn month_days(&self, year: i64, month: u8) -> u8 {
        let length = self.first_day(year + 1) - self.first_day(year);
        match month {
            2 => 29 + u8::from(length % 10 == 5),
            3 => 30 - u8::from(length % 10 == 3),
            6 if !is_leap(year) => 0,
            1 | 5 | 6 | 8 | 10 | 12 => 30,
            _ => 29,
        }
    }

    fn months(&self) -> u8 {
        13
    }

    fn years(&self) -> (i64, i64) {
        (3762, 13_760)
    }
}
