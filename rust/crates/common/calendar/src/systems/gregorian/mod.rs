//! The common calendar, for the calendars that only count its years in another way.

mod algorithm;

pub(super) use algorithm::{month_days, new_year};
