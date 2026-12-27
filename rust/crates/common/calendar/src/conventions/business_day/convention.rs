//! The conventions contracts name for a date that is not a working day.
//!
//! The answer is a second date. Whoever asks keeps the first, because the contract was written with it.

use vimbai_common::temporal::CivilDate;

use crate::business_days::WorkingDays;
use crate::CalendarError;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Convention {
    /// The date stays.
    Unadjusted,
    /// The next working day.
    Following,
    /// The next working day, or the one before when the next is in another month.
    ModifiedFollowing,
    /// The working day before.
    Preceding,
    /// The working day before, or the next when that one is in another month.
    ModifiedPreceding,
    /// The nearest working day. When both are as near, the one after.
    Nearest,
}

impl Convention {
    pub fn adjust(
        self,
        day: CivilDate,
        calendar: &dyn WorkingDays,
    ) -> Result<CivilDate, CalendarError> {
        let same_month =
            |other: CivilDate| (other.year(), other.month()) == (day.year(), day.month());
        let after = || calendar.on_or_after(day);
        let before = || calendar.on_or_before(day);
        match self {
            Self::Unadjusted => Ok(day),
            Self::Following => after(),
            Self::Preceding => before(),
            Self::ModifiedFollowing => {
                let next = after()?;
                if same_month(next) {
                    Ok(next)
                } else {
                    before()
                }
            }
            Self::ModifiedPreceding => {
                let last = before()?;
                if same_month(last) {
                    Ok(last)
                } else {
                    after()
                }
            }
            Self::Nearest => {
                let (last, next) = (before()?, after()?);
                if last.days_until(day) < day.days_until(next) {
                    Ok(last)
                } else {
                    Ok(next)
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::business_days::{BusinessCalendar, WorkingWeek};
    use crate::civil::Weekday;
    use crate::tests::day;

    #[test]
    fn a_date_goes_where_its_convention_says() {
        let week = WorkingWeek::new(&Weekday::ALL[..5]).expect("a week");
        let calendar = BusinessCalendar::new(week);
        let moved = |convention: Convention, from: &str| {
            convention
                .adjust(day(from), &calendar)
                .expect("a day")
                .to_string()
        };
        // Sunday, 31 January 2027, as in the design
        assert_eq!(moved(Convention::Unadjusted, "2027-01-31"), "2027-01-31");
        assert_eq!(moved(Convention::Following, "2027-01-31"), "2027-02-01");
        assert_eq!(
            moved(Convention::ModifiedFollowing, "2027-01-31"),
            "2027-01-29"
        );
        assert_eq!(moved(Convention::Preceding, "2027-01-31"), "2027-01-29");
        assert_eq!(moved(Convention::Nearest, "2027-01-31"), "2027-02-01");
        assert_eq!(moved(Convention::Nearest, "2027-01-30"), "2027-01-29");
        // Sunday, 1 August 2027
        assert_eq!(moved(Convention::Preceding, "2027-08-01"), "2027-07-30");
        assert_eq!(
            moved(Convention::ModifiedPreceding, "2027-08-01"),
            "2027-08-02"
        );
        assert_eq!(
            moved(Convention::ModifiedFollowing, "2027-08-01"),
            "2027-08-02"
        );
        for one in [
            Convention::Following,
            Convention::Preceding,
            Convention::Nearest,
        ] {
            assert_eq!(moved(one, "2027-02-03"), "2027-02-03");
        }
    }
}
