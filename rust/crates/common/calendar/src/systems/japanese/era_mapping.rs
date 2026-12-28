//! The common calendar with years counted from the start of an era.
//!
//! It begins in 1873, when Japan took over the common calendar. An era that is still to come is not known here until it is announced.

use vimbai_common::temporal::CivilDate;

use crate::systems::calendar_algorithm::CalendarAlgorithm;
use crate::systems::gregorian::{month_days, new_year};

/// The first day and the first year of each era, newest first.
const ERAS: [(&str, (u16, u8, u8), i64); 5] = [
    ("Reiwa", (2019, 5, 1), 2019),
    ("Heisei", (1989, 1, 8), 1989),
    ("Showa", (1926, 12, 25), 1926),
    ("Taisho", (1912, 7, 30), 1912),
    ("Meiji", (1873, 1, 1), 1868),
];

pub(in crate::systems) struct Japanese;

/// The era a day is in, with the year of the common calendar that is its first.
pub(in crate::systems) fn era_of(day: CivilDate) -> Option<(&'static str, i64)> {
    let date = (day.year(), day.month(), day.day());
    let era = ERAS.iter().find(|(_, from, _)| *from <= date)?;
    Some((era.0, era.2))
}

pub(in crate::systems) fn first_year_of(era: &str) -> Option<(&'static str, i64)> {
    let era = ERAS
        .iter()
        .find(|(name, ..)| name.eq_ignore_ascii_case(era))?;
    Some((era.0, era.2))
}

impl CalendarAlgorithm for Japanese {
    fn first_day(&self, year: i64) -> i64 {
        new_year(year)
    }

    fn month_days(&self, year: i64, month: u8) -> u8 {
        month_days(year, month)
    }

    fn years(&self) -> (i64, i64) {
        (1873, 9999)
    }
}
