//! The Saka calendar as India reformed it. Its year starts on 22 March, or on 21 March in a leap year.
//!
//! It begins in 1957, when India took it over.

use crate::systems::calendar_algorithm::CalendarAlgorithm;
use crate::systems::gregorian::{month_days, new_year};

const BEHIND: i64 = 78;

pub(in crate::systems) struct Saka;

fn is_leap(year: i64) -> bool {
    month_days(year + BEHIND, 2) == 29
}

impl CalendarAlgorithm for Saka {
    fn first_day(&self, year: i64) -> i64 {
        // 80 days after 1 January in every year
        new_year(year + BEHIND) + 80
    }

    fn month_days(&self, year: i64, month: u8) -> u8 {
        match month {
            1 => 30 + u8::from(is_leap(year)),
            2..=6 => 31,
            _ => 30,
        }
    }

    fn years(&self) -> (i64, i64) {
        (1957 - BEHIND, 9998 - BEHIND)
    }
}
