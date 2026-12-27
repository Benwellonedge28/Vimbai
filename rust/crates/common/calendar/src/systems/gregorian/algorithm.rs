//! Its years and months, which `vimbai_common` works out.

use vimbai_common::temporal::{days_in_month, CivilDate};

/// The day after the last day there is.
const END: i64 = 2_932_897;

/// The day number of 1 January.
pub(in crate::systems) fn new_year(year: i64) -> i64 {
    let first = u16::try_from(year).ok();
    let first = first.and_then(|year| CivilDate::new(year, 1, 1).ok());
    // the year after the last one is asked for as well, to know where the last one ends
    first.map_or(END, CivilDate::day_number)
}

pub(in crate::systems) fn month_days(year: i64, month: u8) -> u8 {
    let year = u16::try_from(year).unwrap_or(0);
    days_in_month(year, month).unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_last_year_ends_where_the_calendar_ends() {
        assert_eq!(new_year(1970), 0);
        assert_eq!(new_year(10_000) - new_year(9999), 365);
        assert_eq!(month_days(2028, 2), 29);
        assert_eq!(month_days(2028, 13), 0);
    }
}
