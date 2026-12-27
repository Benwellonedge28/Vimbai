//! The working days of one business: its week, its holidays, and the days it opens all the same.

use std::collections::{BTreeMap, BTreeSet};

use vimbai_common::temporal::CivilDate;

use super::{WorkingDays, WorkingWeek};
use crate::civil::Weekday;
use crate::holidays::{Holiday, HolidayDefinition, Moved};
use crate::CalendarError;

/// How far a holiday may be moved before its calendar is taken to be wrong.
const FURTHEST: i64 = 31;

/// What one day is to the business.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Day {
    Working,
    /// It would be closed, but it opens, with the reason that was given.
    OpenAnyway(String),
    /// A day of the week it does not work.
    Rest(Weekday),
    Holiday(Holiday),
}

#[derive(Clone, Debug)]
pub struct BusinessCalendar {
    first_week: WorkingWeek,
    /// Other weeks, each from a day on.
    later_weeks: BTreeMap<CivilDate, WorkingWeek>,
    holidays: Vec<HolidayDefinition>,
    open_anyway: BTreeMap<CivilDate, String>,
}

impl BusinessCalendar {
    pub fn new(week: WorkingWeek) -> Self {
        Self {
            first_week: week,
            later_weeks: BTreeMap::new(),
            holidays: Vec::new(),
            open_anyway: BTreeMap::new(),
        }
    }

    /// Another working week from this day on. Days before it keep theirs.
    pub fn change_week(&mut self, from: CivilDate, week: WorkingWeek) {
        self.later_weeks.insert(from, week);
    }

    pub fn add_holiday(&mut self, holiday: HolidayDefinition) {
        self.holidays.push(holiday);
    }

    /// A day the business opens although it is a holiday or a day of rest.
    pub fn open_on(&mut self, day: CivilDate, why: &str) {
        self.open_anyway.insert(day, why.to_owned());
    }

    pub fn week_on(&self, day: CivilDate) -> WorkingWeek {
        let later = self.later_weeks.range(..=day).next_back();
        later.map_or(self.first_week, |(_, week)| *week)
    }

    fn rests_on(&self, day: CivilDate) -> bool {
        !self.week_on(day).works_on(Weekday::of(day))
    }

    /// The holidays that are kept in a year, by day. One that was moved is there twice: on its own day and on the day it is kept as well.
    pub fn holidays_in(&self, year: u16) -> Result<Vec<Holiday>, CalendarError> {
        // one from January may be kept in December, and one from December in January
        let mut own = Vec::new();
        for near in year.saturating_sub(1).max(1)..=year.saturating_add(1).min(9999) {
            for definition in &self.holidays {
                for day in definition.days_in(near)? {
                    // once a day is announced, the expected one no longer counts
                    if !self.holidays.iter().any(|one| one.settles(definition, day)) {
                        own.push((day, definition));
                    }
                }
            }
        }
        own.sort_by_key(|(day, _)| *day);
        let mut taken: BTreeSet<CivilDate> = own.iter().map(|(day, _)| *day).collect();
        let mut kept = Vec::new();
        for (day, definition) in own {
            let holiday = |day, moved_from| Holiday {
                name: definition.name.clone(),
                day,
                moved_from,
                can_differ: definition.can_differ(),
            };
            kept.push(holiday(day, None));
            if let Some(other) = self.moved_to(day, definition.moved, &taken)? {
                taken.insert(other);
                kept.push(holiday(other, Some(day)));
            }
        }
        kept.retain(|one| one.day.year() == year);
        kept.sort_by_key(|one| one.day);
        Ok(kept)
    }

    fn moved_to(
        &self,
        day: CivilDate,
        moved: Moved,
        taken: &BTreeSet<CivilDate>,
    ) -> Result<Option<CivilDate>, CalendarError> {
        let moves = match moved {
            Moved::Never => false,
            Moved::ToNext(only) => {
                self.rests_on(day) && only.is_none_or(|one| one == Weekday::of(day))
            }
            Moved::ToNearest => self.rests_on(day),
        };
        if !moves {
            return Ok(None);
        }
        let free = |away: i64| {
            let other = day.plus_days(away).ok()?;
            (!self.rests_on(other) && !taken.contains(&other)).then_some(other)
        };
        for away in 1..=FURTHEST {
            if let Some(after) = free(away) {
                // the day before is only taken when it is nearer
                return Ok(Some(after));
            }
            if moved == Moved::ToNearest {
                if let Some(before) = free(-away) {
                    return Ok(Some(before));
                }
            }
        }
        Err(CalendarError::NoWorkingDay(day))
    }

    pub fn day(&self, day: CivilDate) -> Result<Day, CalendarError> {
        if let Some(why) = self.open_anyway.get(&day) {
            return Ok(Day::OpenAnyway(why.clone()));
        }
        let mut holidays = self.holidays_in(day.year())?.into_iter();
        if let Some(holiday) = holidays.find(|one| one.day == day) {
            return Ok(Day::Holiday(holiday));
        }
        Ok(if self.rests_on(day) {
            Day::Rest(Weekday::of(day))
        } else {
            Day::Working
        })
    }
}

impl WorkingDays for BusinessCalendar {
    fn is_working(&self, day: CivilDate) -> Result<bool, CalendarError> {
        if self.open_anyway.contains_key(&day) {
            return Ok(true);
        }
        if self.rests_on(day) {
            return Ok(false);
        }
        let holidays = self.holidays_in(day.year())?;
        Ok(holidays.iter().all(|one| one.day != day))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::holidays::rules::CalendarDay;
    use crate::holidays::rules::{Easter, FixedDate, Tradition, WeekdayOccurrence, Which};
    use crate::holidays::Rule;
    use crate::systems::CalendarSystem;
    use crate::tests::day;
    use vimbai_common::temporal::DatePeriod;
    use Weekday::{Friday, Monday, Saturday, Sunday, Thursday, Tuesday, Wednesday};

    const WEEK: [Weekday; 5] = [Monday, Tuesday, Wednesday, Thursday, Friday];

    fn calendar(days: &[Weekday]) -> BusinessCalendar {
        BusinessCalendar::new(WorkingWeek::new(days).expect("a week"))
    }

    fn holiday(name: &str, rule: Rule, moved: Moved) -> HolidayDefinition {
        HolidayDefinition {
            name: name.into(),
            rule,
            moved,
            first_year: None,
            last_year: None,
        }
    }

    fn fixed(month: u8, day: u8) -> Rule {
        Rule::EachYear(FixedDate::new(month, day).expect("a day"))
    }

    fn kept(calendar: &BusinessCalendar, year: u16) -> Vec<String> {
        let kept = calendar.holidays_in(year).expect("holidays");
        kept.iter()
            .map(|one| match one.moved_from {
                None => format!("{} {}", one.day, one.name),
                Some(from) => format!("{} {} from {from}", one.day, one.name),
            })
            .collect()
    }

    #[test]
    fn a_week_and_holidays_say_what_each_day_is() {
        let mut shop = calendar(&WEEK);
        shop.add_holiday(holiday("Workers' Day", fixed(5, 1), Moved::Never));
        assert_eq!(shop.day(day("2026-04-30")), Ok(Day::Working));
        assert!(
            matches!(shop.day(day("2026-05-01")), Ok(Day::Holiday(one)) if one.name == "Workers' Day")
        );
        assert_eq!(shop.day(day("2026-05-02")), Ok(Day::Rest(Saturday)));
        shop.open_on(day("2026-05-02"), "stock-taking");
        assert_eq!(
            shop.day(day("2026-05-02")),
            Ok(Day::OpenAnyway("stock-taking".into()))
        );
        assert_eq!(shop.on_or_after(day("2026-05-01")), Ok(day("2026-05-02")));
        assert_eq!(shop.on_or_before(day("2026-05-01")), Ok(day("2026-04-30")));
    }

    #[test]
    fn a_holiday_on_a_sunday_is_kept_on_the_next_free_day() {
        let mut shop = calendar(&WEEK);
        let sunday = Moved::ToNext(Some(Sunday));
        shop.add_holiday(holiday("Christmas Day", fixed(12, 25), sunday));
        shop.add_holiday(holiday("Boxing Day", fixed(12, 26), sunday));
        // 25 December 2022 was a Sunday, and the Monday was a holiday already
        assert_eq!(
            kept(&shop, 2022),
            [
                "2022-12-25 Christmas Day",
                "2022-12-26 Boxing Day",
                "2022-12-27 Christmas Day from 2022-12-25"
            ]
        );
        // on a Saturday it stays, because only Sunday moves here
        assert_eq!(kept(&shop, 2021).len(), 3);
        let mut any = calendar(&WEEK);
        any.add_holiday(holiday("Christmas Day", fixed(12, 25), Moved::ToNext(None)));
        any.add_holiday(holiday("Boxing Day", fixed(12, 26), Moved::ToNext(None)));
        assert_eq!(
            kept(&any, 2021)[2..],
            [
                "2021-12-27 Christmas Day from 2021-12-25",
                "2021-12-28 Boxing Day from 2021-12-26"
            ]
        );
    }

    #[test]
    fn a_holiday_moved_to_the_nearest_day_may_be_kept_the_year_before() {
        let mut shop = calendar(&WEEK);
        shop.add_holiday(holiday("New Year's Day", fixed(1, 1), Moved::ToNearest));
        // 1 January 2022 was a Saturday and 1 January 2023 a Sunday
        assert_eq!(
            kept(&shop, 2021),
            [
                "2021-01-01 New Year's Day",
                "2021-12-31 New Year's Day from 2022-01-01"
            ]
        );
        assert_eq!(kept(&shop, 2022), ["2022-01-01 New Year's Day"]);
        assert_eq!(
            kept(&shop, 2023)[1],
            "2023-01-02 New Year's Day from 2023-01-01"
        );
        assert_eq!(shop.is_working(day("2021-12-31")), Ok(false));
        // the first and last years there are
        assert!(shop.holidays_in(1).is_ok() && shop.holidays_in(9999).is_ok());
    }

    #[test]
    fn a_business_that_works_on_sundays_moves_nothing() {
        let mut shop = calendar(&Weekday::ALL);
        shop.add_holiday(holiday("Christmas Day", fixed(12, 25), Moved::ToNext(None)));
        assert_eq!(kept(&shop, 2022), ["2022-12-25 Christmas Day"]);
        assert_eq!(shop.is_working(day("2022-12-24")), Ok(true));
    }

    #[test]
    fn a_week_can_change_and_days_before_keep_theirs() {
        let mut shop = calendar(&WEEK);
        let sunday_to_thursday = WorkingWeek::new(&[Sunday, Monday, Tuesday, Wednesday, Thursday]);
        shop.change_week(day("2027-01-01"), sunday_to_thursday.expect("a week"));
        assert_eq!(shop.is_working(day("2026-12-25")), Ok(true));
        assert_eq!(shop.is_working(day("2027-01-01")), Ok(false));
        assert_eq!(shop.is_working(day("2027-01-03")), Ok(true));
    }

    #[test]
    fn a_holiday_is_kept_only_in_its_years() {
        let mut shop = calendar(&WEEK);
        let mut one = holiday("Founders' Day", fixed(8, 4), Moved::Never);
        (one.first_year, one.last_year) = (Some(2025), Some(2026));
        shop.add_holiday(one);
        let years = [2024, 2025, 2026, 2027].map(|year| kept(&shop, year).len());
        assert_eq!(years, [0, 1, 1, 0]);
    }

    #[test]
    fn working_days_are_added_and_counted() {
        let mut shop = calendar(&WEEK);
        let easter = |days| Rule::Easter(Easter::new(Tradition::Western, days).expect("a rule"));
        shop.add_holiday(holiday("Good Friday", easter(-2), Moved::Never));
        shop.add_holiday(holiday("Easter Monday", easter(1), Moved::Never));
        let after = |from: &str, count| shop.plus_working_days(day(from), count);
        // Easter 2026 is on 5 April
        assert_eq!(after("2026-04-02", 1), Ok(day("2026-04-07")));
        assert_eq!(after("2026-04-07", -1), Ok(day("2026-04-02")));
        assert_eq!(after("2026-04-04", 0), Ok(day("2026-04-07")));
        assert_eq!(after("2026-04-04", 1), Ok(day("2026-04-07")));
        assert_eq!(after("2026-04-02", 10), Ok(day("2026-04-20")));
        assert!(after("2026-04-02", 8_001).is_err());
        let april = DatePeriod::new(day("2026-04-01"), day("2026-04-30")).expect("days");
        assert_eq!(shop.working_days_in(april), Ok(20));
    }

    #[test]
    fn a_business_that_is_always_closed_has_no_next_working_day() {
        let mut shop = calendar(&[Monday]);
        for month in 1..=12 {
            for which in [
                Which::First,
                Which::Second,
                Which::Third,
                Which::Fourth,
                Which::Last,
            ] {
                let rule = WeekdayOccurrence::new(month, Monday, which, 0).expect("a rule");
                shop.add_holiday(holiday("Closed", Rule::Weekday(rule), Moved::Never));
            }
        }
        // a fifth Monday that is not the last cannot be, so nothing is left
        assert_eq!(
            shop.on_or_after(day("2026-01-01")),
            Err(CalendarError::NoWorkingDay(day("2026-01-01")))
        );
    }

    #[test]
    fn a_holiday_of_the_moon_is_expected_until_its_day_is_announced() {
        let mut calendar = calendar(&[Weekday::Monday, Weekday::Friday]);
        let eid = CalendarDay::new(CalendarSystem::UmmAlQura, 10, 1, 0).expect("a day");
        calendar.add_holiday(holiday(
            "Eid al-Fitr",
            Rule::OtherCalendar(eid),
            Moved::Never,
        ));
        let of = |calendar: &BusinessCalendar, year| {
            let days = calendar.holidays_in(year).expect("holidays").into_iter();
            days.map(|one| (one.day.to_string(), one.can_differ))
                .collect::<Vec<_>>()
        };
        assert_eq!(of(&calendar, 2027), [("2027-03-09".to_owned(), true)]);
        // the moon was seen a day later. The next year is still expected
        let announced = Rule::Once(day("2027-03-10"));
        calendar.add_holiday(holiday("eid al-fitr", announced, Moved::Never));
        assert_eq!(of(&calendar, 2027), [("2027-03-10".to_owned(), false)]);
        assert_eq!(of(&calendar, 2028), [("2028-02-26".to_owned(), true)]);
    }
}
