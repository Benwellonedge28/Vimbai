//! The ways contracts count days. A contract names one, and nobody may use another instead, so there is no usual one here.

use vimbai_common::temporal::{days_in_month, CivilDate};

use super::actual_actual_afb::actual_actual_afb;
use super::actual_actual_icma::actual_actual_icma;
use super::actual_actual_isda::actual_actual_isda;
use super::thirty_360_us::{thirty_360, Thirty};
use super::YearFraction;
use crate::CalendarError;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DayCount {
    /// The days there are, in a year of 360.
    Actual360,
    /// The days there are, in a year of 365, also in a leap year.
    Actual365Fixed,
    /// The days there are, in a year of 366 when 29 February matters. For interest paid once a year it matters when it lies after the
    /// first day and up to the last. For interest paid more often the year the period ends in has to be a leap year.
    Actual365L { paid_yearly: bool },
    /// Each day belongs to its own year of 365 or 366.
    ActualActualIsda,
    /// Each period of interest is the same part of a year, whatever its days. `pays_on` is any day interest is paid on.
    ActualActualIcma { pays_on: CivilDate, months: u8 },
    /// Whole years counted back from the end, and the rest in a year of 365, or 366 with a 29 February in it.
    ActualActualAfb,
    /// Months of 30 days. The 31st is the 30th, at the end only when the start was the 30th or 31st.
    Thirty360Bond,
    /// The same, and the last day of February is the 30th as well.
    Thirty360Us,
    /// Months of 30 days. The 31st is always the 30th.
    ThirtyE360,
    /// The last day of every month is the 30th, but not the last day of February on which the contract ends.
    ThirtyE360Isda { contract_ends: CivilDate },
    /// The 31st is the 30th at the start and the 1st of the next month at the end.
    ThirtyEPlus360,
    /// 29 February is not counted, in a year of 365.
    NoLeap365,
}

impl DayCount {
    /// The part of a year from one day to another. The first day counts and the last does not.
    pub fn fraction(self, from: CivilDate, to: CivilDate) -> Result<YearFraction, CalendarError> {
        let days = from.days_until(to);
        if days < 0 {
            return Err(CalendarError::Definition(
                "the last day of a period comes after the first",
            ));
        }
        let thirty = |kind| YearFraction::new(thirty_360(kind, from, to), 360);
        Ok(match self {
            Self::Actual360 => YearFraction::new(days, 360),
            Self::Actual365Fixed => YearFraction::new(days, 365),
            Self::Actual365L { paid_yearly } => {
                let long = if paid_yearly {
                    leap_days_after(from, to) > 0
                } else {
                    is_leap(to.year())
                };
                YearFraction::new(days, if long { 366 } else { 365 })
            }
            Self::ActualActualIsda => actual_actual_isda(from, to)?,
            Self::ActualActualIcma { pays_on, months } => {
                actual_actual_icma(from, to, pays_on, months)?
            }
            Self::ActualActualAfb => actual_actual_afb(from, to)?,
            Self::Thirty360Bond => thirty(Thirty::Bond),
            Self::Thirty360Us => thirty(Thirty::Us),
            Self::ThirtyE360 => thirty(Thirty::European),
            Self::ThirtyE360Isda { contract_ends } => thirty(Thirty::Isda { contract_ends }),
            Self::ThirtyEPlus360 => thirty(Thirty::EuropeanPlus),
            Self::NoLeap365 => YearFraction::new(days - leap_days_after(from, to), 365),
        })
    }
}

pub(super) fn is_leap(year: u16) -> bool {
    days_in_month(year, 2) == Ok(29)
}

/// How many 29 Februaries there are after a day, up to and with another.
fn leap_days_after(from: CivilDate, to: CivilDate) -> i64 {
    let mut found = 0;
    for year in (from.year()..=to.year()).filter(|year| is_leap(*year)) {
        let there = CivilDate::new(year, 2, 29).is_ok_and(|day| from < day && day <= to);
        found += i64::from(there);
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::day;

    /// Whether a fraction is so many days of so many.
    fn is(rule: DayCount, from: &str, to: &str, above: i64, below: i64) {
        assert_eq!(
            rule.fraction(day(from), day(to)),
            Ok(YearFraction::new(above, below)),
            "{rule:?} {from} {to}"
        );
    }

    #[test]
    fn days_are_counted_over_360_or_365() {
        is(DayCount::Actual360, "2026-01-01", "2026-04-01", 90, 360);
        is(
            DayCount::Actual365Fixed,
            "2028-01-01",
            "2029-01-01",
            366,
            365,
        );
        is(DayCount::NoLeap365, "2028-01-01", "2029-01-01", 365, 365);
        is(DayCount::NoLeap365, "2028-02-29", "2028-03-01", 1, 365);
        is(DayCount::NoLeap365, "2028-02-28", "2028-02-29", 0, 365);
        for rule in [
            DayCount::Actual360,
            DayCount::ActualActualIsda,
            DayCount::ThirtyE360,
        ] {
            is(rule, "2028-02-29", "2028-02-29", 0, 1);
            assert!(rule.fraction(day("2026-01-02"), day("2026-01-01")).is_err());
        }
    }

    #[test]
    fn a_year_of_366_depends_on_how_often_interest_is_paid() {
        let yearly = DayCount::Actual365L { paid_yearly: true };
        let oftener = DayCount::Actual365L { paid_yearly: false };
        is(yearly, "2027-07-01", "2028-07-01", 366, 366);
        is(yearly, "2028-02-29", "2029-02-28", 365, 365);
        is(yearly, "2027-08-01", "2028-02-29", 212, 366);
        is(oftener, "2028-07-01", "2028-12-31", 183, 366);
        is(oftener, "2028-07-01", "2029-01-01", 184, 365);
    }

    #[test]
    fn months_of_30_days_differ_at_their_ends() {
        use DayCount::{Thirty360Bond, Thirty360Us, ThirtyE360, ThirtyE360Isda, ThirtyEPlus360};
        let isda = |ends: &str| ThirtyE360Isda {
            contract_ends: day(ends),
        };
        // from the 15th to the 31st
        is(Thirty360Bond, "2026-01-15", "2026-01-31", 16, 360);
        is(Thirty360Us, "2026-01-15", "2026-01-31", 16, 360);
        is(ThirtyE360, "2026-01-15", "2026-01-31", 15, 360);
        is(ThirtyEPlus360, "2026-01-15", "2026-01-31", 16, 360);
        // from one 31st to another
        for rule in [Thirty360Bond, Thirty360Us, ThirtyE360, isda("2030-01-01")] {
            is(rule, "2026-03-31", "2026-05-31", 60, 360);
        }
        is(ThirtyEPlus360, "2026-03-31", "2026-05-31", 61, 360);
        // from the end of February
        is(Thirty360Bond, "2027-02-28", "2027-03-31", 33, 360);
        is(Thirty360Us, "2027-02-28", "2027-03-31", 30, 360);
        is(ThirtyE360, "2027-02-28", "2027-03-31", 32, 360);
        is(isda("2030-01-01"), "2027-02-28", "2027-03-31", 30, 360);
        is(Thirty360Us, "2027-02-28", "2028-02-29", 360, 360);
        // to the end of February, unless the contract ends there
        is(isda("2030-01-01"), "2027-01-31", "2027-02-28", 30, 360);
        is(isda("2027-02-28"), "2027-01-31", "2027-02-28", 28, 360);
        is(ThirtyE360, "2027-01-31", "2027-02-28", 28, 360);
        // over the end of a year
        is(ThirtyEPlus360, "2026-12-01", "2026-12-31", 30, 360);
    }
}
