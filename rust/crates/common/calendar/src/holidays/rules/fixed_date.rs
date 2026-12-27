//! The same date every year, such as 18 April.

use vimbai_common::temporal::CivilDate;

use crate::CalendarError;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FixedDate {
    month: u8,
    day: u8,
}

impl FixedDate {
    pub fn new(month: u8, day: u8) -> Result<Self, CalendarError> {
        // 2000 was a leap year
        CivilDate::new(2000, month, day)?;
        Ok(Self { month, day })
    }

    /// 29 February is only there in a leap year.
    pub fn day_in(self, year: u16) -> Result<Option<CivilDate>, CalendarError> {
        CivilDate::new(year, 1, 1)?;
        Ok(CivilDate::new(year, self.month, self.day).ok())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::day;

    #[test]
    fn a_date_comes_back_every_year_it_exists() {
        let rule = FixedDate::new(4, 18).expect("a rule");
        assert_eq!(rule.day_in(2026), Ok(Some(day("2026-04-18"))));
        let leap = FixedDate::new(2, 29).expect("a rule");
        assert_eq!(leap.day_in(2027), Ok(None));
        assert_eq!(leap.day_in(2028), Ok(Some(day("2028-02-29"))));
        assert!(FixedDate::new(2, 30).is_err() && FixedDate::new(13, 1).is_err());
        assert!(rule.day_in(0).is_err());
    }
}
