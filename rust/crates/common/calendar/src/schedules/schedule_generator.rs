//! Works out the periods of a contract.

use vimbai_common::temporal::CivilDate;

use super::{CountedFrom, OddPeriod, ScheduleDefinition, SchedulePeriod};
use crate::arithmetic::plus_months;
use crate::business_days::WorkingDays;
use crate::conventions::business_day::Convention;
use crate::CalendarError;

/// A hundred years of months.
const MOST: usize = 1_200;

impl ScheduleDefinition<'_> {
    pub fn periods(&self) -> Result<Vec<SchedulePeriod>, CalendarError> {
        if self.first_day >= self.last_day {
            return Err(CalendarError::Definition(
                "a contract ends after the day it starts",
            ));
        }
        let mut whole = 0;
        let mut days = Vec::new();
        let from_start = self.counted_from == CountedFrom::Start;
        let (near, far, step) = if from_start {
            (self.first_day, self.last_day, 1)
        } else {
            (self.last_day, self.first_day, -1)
        };
        let mut day = near;
        while (from_start && day < far) || (!from_start && day > far) {
            days.push(day);
            whole += 1;
            if days.len() > MOST {
                return Err(CalendarError::Definition(
                    "a contract has at most 1200 periods",
                ));
            }
            let months = whole * step * i64::from(self.months.get());
            // always counted from the end that was chosen, so that a February does not shorten the months after it
            day = plus_months(near, months, self.month_end)?;
        }
        let fits = day == far;
        // with only one period there is none beside it to make longer
        if !fits && self.odd_period == OddPeriod::Long && days.len() > 1 {
            days.pop();
        }
        days.push(far);
        if !from_start {
            days.reverse();
        }
        let count = days.len() - 1;
        let odd = match (fits, from_start) {
            (true, _) => None,
            (false, true) => Some(count),
            (false, false) => Some(1),
        };
        days.windows(2)
            .zip(1..)
            .map(|(ends, number)| {
                let (starts, ends) = (ends[0], ends[1]);
                let pays_on = self.paid(ends)?;
                let fixes_on = match self.fixes_before {
                    None => None,
                    Some(before) => {
                        let calendar = self.working_days()?;
                        // counted back from a working day, so nothing before is that day or the one before it
                        let from = calendar.on_or_before(starts)?;
                        Some(calendar.plus_working_days(from, -before)?)
                    }
                };
                Ok(SchedulePeriod {
                    number,
                    starts,
                    ends,
                    is_whole: odd != Some(number),
                    pays_on,
                    fixes_on,
                })
            })
            .collect()
    }

    fn paid(&self, ends: CivilDate) -> Result<CivilDate, CalendarError> {
        let moved = match self.convention {
            Convention::Unadjusted => ends,
            convention => convention.adjust(ends, self.working_days()?)?,
        };
        if self.pays_after == 0 {
            return Ok(moved);
        }
        self.working_days()?
            .plus_working_days(moved, self.pays_after)
    }

    fn working_days(&self) -> Result<&dyn WorkingDays, CalendarError> {
        self.calendar.ok_or(CalendarError::Definition(
            "working days are asked for, and nobody said which they are",
        ))
    }
}

#[cfg(test)]
mod tests {
    use std::num::NonZeroU16;

    use super::*;
    use crate::arithmetic::MonthEnd;
    use crate::business_days::{BusinessCalendar, WorkingWeek};
    use crate::civil::Weekday;
    use crate::tests::day;

    fn contract(first: &str, last: &str, months: u16) -> ScheduleDefinition<'static> {
        ScheduleDefinition {
            first_day: day(first),
            last_day: day(last),
            months: NonZeroU16::new(months).expect("above nothing"),
            month_end: MonthEnd::Last,
            counted_from: CountedFrom::Start,
            odd_period: OddPeriod::Short,
            convention: Convention::Unadjusted,
            pays_after: 0,
            fixes_before: None,
            calendar: None,
        }
    }

    fn shown(contract: &ScheduleDefinition) -> Vec<String> {
        let periods = contract.periods().expect("periods");
        for pair in periods.windows(2) {
            assert_eq!(pair[0].ends, pair[1].starts);
        }
        assert_eq!(periods[0].starts, contract.first_day);
        periods
            .iter()
            .map(|one| {
                let odd = if one.is_whole { "" } else { " odd" };
                format!("{} {}{odd}", one.number, one.ends)
            })
            .collect()
    }

    #[test]
    fn whole_periods_fill_the_contract() {
        assert_eq!(
            shown(&contract("2026-08-31", "2028-02-29", 6)),
            ["1 2027-02-28", "2 2027-08-31", "3 2028-02-29"]
        );
    }

    #[test]
    fn days_left_over_are_a_short_or_a_long_period_at_the_other_end() {
        let mut loan = contract("2027-01-15", "2027-07-01", 2);
        assert_eq!(
            shown(&loan),
            ["1 2027-03-15", "2 2027-05-15", "3 2027-07-01 odd"]
        );
        loan.odd_period = OddPeriod::Long;
        assert_eq!(shown(&loan), ["1 2027-03-15", "2 2027-07-01 odd"]);
        loan.counted_from = CountedFrom::End;
        assert_eq!(shown(&loan), ["1 2027-05-01 odd", "2 2027-07-01"]);
        loan.odd_period = OddPeriod::Short;
        assert_eq!(
            shown(&loan),
            ["1 2027-03-01 odd", "2 2027-05-01", "3 2027-07-01"]
        );
        // shorter than one period, there is nothing to join
        for odd_period in [OddPeriod::Short, OddPeriod::Long] {
            let short = ScheduleDefinition {
                odd_period,
                ..contract("2027-01-15", "2027-02-01", 2)
            };
            assert_eq!(shown(&short), ["1 2027-02-01 odd"]);
        }
    }

    #[test]
    fn payments_move_to_working_days_and_the_periods_stay() {
        let week = WorkingWeek::new(&Weekday::ALL[..5]).expect("a week");
        let calendar = BusinessCalendar::new(week);
        // 31 January 2027 is a Sunday
        let mut bond = ScheduleDefinition {
            convention: Convention::ModifiedFollowing,
            fixes_before: Some(2),
            calendar: Some(&calendar),
            ..contract("2026-12-31", "2027-02-28", 1)
        };
        let first = bond.periods().expect("periods")[0];
        assert_eq!(first.ends, day("2027-01-31"));
        assert_eq!(first.pays_on, day("2027-01-29"));
        assert_eq!(first.fixes_on, Some(day("2026-12-29")));
        bond.pays_after = 2;
        assert_eq!(
            bond.periods().expect("periods")[0].pays_on,
            day("2027-02-02")
        );
        bond.calendar = None;
        assert!(bond.periods().is_err());
    }

    #[test]
    fn a_contract_that_cannot_be_is_refused() {
        assert!(contract("2027-01-01", "2027-01-01", 1).periods().is_err());
        assert!(contract("2027-01-01", "2026-01-01", 1).periods().is_err());
        assert!(contract("1800-01-01", "2026-01-01", 1).periods().is_err());
        let mut refused = contract("2027-01-31", "2027-06-30", 1);
        refused.month_end = MonthEnd::Refuse;
        assert!(refused.periods().is_err());
    }
}
