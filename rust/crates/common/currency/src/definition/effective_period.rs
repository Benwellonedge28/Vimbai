//! When a currency was used.

use vimbai_common::temporal::CivilDate;

use crate::CurrencyError;

/// The first and the last day, both included. A first day that is not recorded is `None`, and so is the last day of a currency
/// still in use.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct EffectivePeriod {
    first: Option<CivilDate>,
    last: Option<CivilDate>,
}

impl EffectivePeriod {
    /// In use, since a day that is not recorded here.
    pub const NOT_RECORDED: Self = Self {
        first: None,
        last: None,
    };

    pub fn new(first: Option<CivilDate>, last: Option<CivilDate>) -> Result<Self, CurrencyError> {
        match (first, last) {
            (Some(first), Some(last)) if first > last => Err(
                CurrencyError::InvalidEffectivePeriod("a period of use".into()),
            ),
            _ => Ok(Self { first, last }),
        }
    }

    pub fn first(self) -> Option<CivilDate> {
        self.first
    }

    pub fn last(self) -> Option<CivilDate> {
        self.last
    }

    pub fn includes(self, day: CivilDate) -> bool {
        self.first.is_none_or(|first| first <= day) && self.last.is_none_or(|last| day <= last)
    }

    /// The days both have in common, or `None` when there are none.
    pub fn within(self, other: Self) -> Option<Self> {
        let first = self.first.max(other.first);
        let last = match (self.last, other.last) {
            (Some(one), Some(two)) => Some(one.min(two)),
            (one, two) => one.or(two),
        };
        Self::new(first, last).ok()
    }

    pub fn overlaps(self, other: Self) -> bool {
        let starts_in_time = |one: Self, other: Self| match (one.first, other.last) {
            (Some(first), Some(last)) => first <= last,
            _ => true,
        };
        starts_in_time(self, other) && starts_in_time(other, self)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn day(year: u16) -> Option<CivilDate> {
        Some(CivilDate::new(year, 6, 15).expect("a day"))
    }

    fn period(first: Option<CivilDate>, last: Option<CivilDate>) -> EffectivePeriod {
        EffectivePeriod::new(first, last).expect("a period")
    }

    #[test]
    fn both_ends_are_days_of_use() {
        let used = period(day(2009), day(2019));
        for inside in [2009, 2015, 2019] {
            assert!(used.includes(day(inside).expect("a day")), "{inside}");
        }
        assert!(!used.includes(day(2008).expect("a day")));
        assert!(!used.includes(day(2020).expect("a day")));
        assert!(EffectivePeriod::new(day(2019), day(2009)).is_err());
    }

    #[test]
    fn two_periods_share_the_days_between_the_later_start_and_the_earlier_end() {
        let one = period(day(2009), None);
        assert_eq!(
            one.within(period(None, day(2019))),
            Some(period(day(2009), day(2019)))
        );
        assert_eq!(one.within(EffectivePeriod::NOT_RECORDED), Some(one));
        assert_eq!(one.within(period(None, day(2008))), None);
    }

    #[test]
    fn an_end_that_is_not_known_may_meet_anything() {
        let old = period(None, day(2009));
        let later = period(day(2019), None);
        assert!(!old.overlaps(later) && !later.overlaps(old));
        assert!(
            old.overlaps(period(day(2009), None)),
            "the last day is shared"
        );
        assert!(EffectivePeriod::NOT_RECORDED.overlaps(old));
    }
}
