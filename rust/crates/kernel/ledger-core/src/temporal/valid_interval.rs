//! A span of days something is valid for: from its first day, up to but not including its end. An open end runs on. Spans on different
//! calendars are not compared.

use vimbai_common::temporal::CivilDate;

use crate::foundation::errors::LedgerError;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ValidInterval {
    pub calendar: String,
    pub from: CivilDate,
    pub until: Option<CivilDate>,
}

impl ValidInterval {
    pub fn new(
        calendar: &str,
        from: CivilDate,
        until: Option<CivilDate>,
    ) -> Result<Self, LedgerError> {
        if until.is_some_and(|end| end <= from) {
            return Err(LedgerError::Unreadable {
                what: "a span that ends after it starts",
                said: calendar.to_owned(),
            });
        }
        Ok(Self {
            calendar: calendar.to_owned(),
            from,
            until,
        })
    }

    pub fn holds(&self, day: CivilDate) -> bool {
        self.from <= day && self.until.is_none_or(|end| day < end)
    }

    pub fn overlaps(&self, other: &Self) -> Result<bool, LedgerError> {
        if self.calendar != other.calendar {
            return Err(LedgerError::IncomparableCut);
        }
        let starts_before_other_ends = other.until.is_none_or(|end| self.from < end);
        let other_starts_before_self_ends = self.until.is_none_or(|end| other.from < end);
        Ok(starts_before_other_ends && other_starts_before_self_ends)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_end_day_is_outside_and_spans_on_two_calendars_do_not_compare() {
        let day = |m, d| CivilDate::new(2027, m, d).unwrap();
        let jan = ValidInterval::new("gregorian", day(1, 1), Some(day(2, 1))).unwrap();
        let feb = ValidInterval::new("gregorian", day(2, 1), None).unwrap();
        assert!(jan.holds(day(1, 31)) && !jan.holds(day(2, 1)));
        assert_eq!(jan.overlaps(&feb), Ok(false));
        let fiscal = ValidInterval::new("fiscal", day(1, 15), None).unwrap();
        assert!(jan.overlaps(&fiscal).is_err());
        assert!(ValidInterval::new("gregorian", day(2, 1), Some(day(1, 1))).is_err());
    }
}
