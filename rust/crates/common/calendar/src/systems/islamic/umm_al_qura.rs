//! The Umm al-Qura calendar, which Saudi Arabia publishes for its offices.
//!
//! Its months are published and not worked out, so they are a table. It holds only the years in which two independent sources agree on every
//! month: the Unicode library (ICU 78) and the package `hijridate` 2.7, compared on 2026-12-27. Outside them they differ, so those years are
//! refused.

use crate::systems::calendar_algorithm::CalendarAlgorithm;

pub(in crate::systems) struct UmmAlQura;

const FIRST_YEAR: i64 = 1420;

/// 1 Muharram 1420, which was 17 April 1999.
const FIRST_DAY: i64 = 10698;

/// One year each. The lowest bit is the first month, and a set bit is a month of 30 days.
const LONG_MONTHS: [u16; 31] = [
    0xbd2, 0xbc4, 0xb89, 0xa95, 0x52d, 0x5ad, 0xb6a, 0x6d4, 0xdc9, 0xd92, 0xaa6, 0x956, 0x2ae,
    0x56d, 0x36a, 0xb55, 0xaaa, 0x94d, 0x49d, 0x95d, 0x2ba, 0x5b5, 0x5aa, 0xd55, 0xa9a, 0x92e,
    0x26e, 0x55d, 0xada, 0x6d4, 0x6a5,
];

fn long_months(year: i64) -> u16 {
    usize::try_from(year - FIRST_YEAR)
        .ok()
        .and_then(|place| LONG_MONTHS.get(place))
        .copied()
        .unwrap_or(0)
}

impl CalendarAlgorithm for UmmAlQura {
    fn first_day(&self, year: i64) -> i64 {
        let days = |year| 12 * 29 + i64::from(long_months(year).count_ones());
        FIRST_DAY + (FIRST_YEAR..year).map(days).sum::<i64>()
    }

    fn month_days(&self, year: i64, month: u8) -> u8 {
        29 + u8::from(long_months(year) >> (month - 1) & 1 == 1)
    }

    fn years(&self) -> (i64, i64) {
        (FIRST_YEAR, FIRST_YEAR + LONG_MONTHS.len() as i64 - 1)
    }
}
