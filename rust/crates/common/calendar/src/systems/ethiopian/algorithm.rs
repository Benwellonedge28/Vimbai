//! The Coptic months under other names, with years counted from the Incarnation. The year starts on 11 or 12 September.

use crate::systems::calendar_algorithm::CalendarAlgorithm;
use crate::systems::coptic::alexandrian_month_days;

pub(in crate::systems) struct Ethiopian;

impl CalendarAlgorithm for Ethiopian {
    fn first_day(&self, year: i64) -> i64 {
        -716_367 + 365 * (year - 1) + year.div_euclid(4)
    }

    fn month_days(&self, year: i64, month: u8) -> u8 {
        alexandrian_month_days(year, month)
    }

    fn months(&self) -> u8 {
        13
    }

    fn years(&self) -> (i64, i64) {
        (1, 9991)
    }
}
