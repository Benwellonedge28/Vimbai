//! The official calendar of Thailand: the common calendar, 543 years ahead.
//!
//! It begins in 1941, when the Thai year first started on 1 January.

use crate::systems::calendar_algorithm::CalendarAlgorithm;
use crate::systems::gregorian::{month_days, new_year};

const AHEAD: i64 = 543;

pub(in crate::systems) struct Buddhist;

impl CalendarAlgorithm for Buddhist {
    fn first_day(&self, year: i64) -> i64 {
        new_year(year - AHEAD)
    }

    fn month_days(&self, year: i64, month: u8) -> u8 {
        month_days(year - AHEAD, month)
    }

    fn years(&self) -> (i64, i64) {
        (1941 + AHEAD, 9999 + AHEAD)
    }
}
