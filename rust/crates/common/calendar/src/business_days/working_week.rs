//! The weekdays a business works. There is no usual week: Saturday and Sunday are working days for whoever says so.

use crate::civil::Weekday;
use crate::CalendarError;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WorkingWeek([bool; 7]);

impl WorkingWeek {
    pub fn new(days: &[Weekday]) -> Result<Self, CalendarError> {
        if days.is_empty() {
            return Err(CalendarError::Definition(
                "a working week has at least one working day",
            ));
        }
        Ok(Self(Weekday::ALL.map(|one| days.contains(&one))))
    }

    pub fn works_on(self, weekday: Weekday) -> bool {
        self.0[usize::from(weekday.number() - 1)]
    }

    /// From Monday to Sunday.
    pub fn days(self) -> Vec<Weekday> {
        let mut days = Weekday::ALL.to_vec();
        days.retain(|one| self.works_on(*one));
        days
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_week_has_the_days_it_was_given_and_never_none() {
        use Weekday::{Friday, Monday, Saturday, Sunday, Thursday};
        let week = WorkingWeek::new(&[Sunday, Monday, Thursday, Monday]).expect("a week");
        assert_eq!(week.days(), [Monday, Thursday, Sunday]);
        assert!(!week.works_on(Friday) && !week.works_on(Saturday));
        assert!(WorkingWeek::new(&[]).is_err());
    }
}
