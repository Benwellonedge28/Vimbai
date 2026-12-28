//! The other calendars, by name, and a day as each of them writes it.

use vimbai_common::errors::TemporalError;
use vimbai_common::temporal::CivilDate;

use super::calendar_algorithm::CalendarAlgorithm;
use super::japanese::{era_of, first_year_of};
use super::Certainty;
use super::{buddhist, coptic, ethiopian, hebrew, indian, islamic, japanese, julian, persian};
use crate::localisation::month_name;
use crate::CalendarError;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CalendarSystem {
    Buddhist,
    Coptic,
    Ethiopian,
    Hebrew,
    Indian,
    Islamic,
    Japanese,
    Julian,
    Persian,
    UmmAlQura,
}

/// A day as another calendar writes it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NamedDate {
    pub system: CalendarSystem,
    /// Such as Reiwa. Only the Japanese calendar counts its years by era.
    pub era: Option<&'static str>,
    pub year: i64,
    pub month: u8,
    pub day: u8,
}

impl CalendarSystem {
    pub const ALL: [CalendarSystem; 10] = [
        Self::Buddhist,
        Self::Coptic,
        Self::Ethiopian,
        Self::Hebrew,
        Self::Indian,
        Self::Islamic,
        Self::Japanese,
        Self::Julian,
        Self::Persian,
        Self::UmmAlQura,
    ];

    /// A word for programs. It never changes.
    pub fn code(self) -> &'static str {
        match self {
            Self::Buddhist => "buddhist",
            Self::Coptic => "coptic",
            Self::Ethiopian => "ethiopian",
            Self::Hebrew => "hebrew",
            Self::Indian => "indian",
            Self::Islamic => "islamic",
            Self::Japanese => "japanese",
            Self::Julian => "julian",
            Self::Persian => "persian",
            Self::UmmAlQura => "umm_al_qura",
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Buddhist => "Buddhist (Thailand)",
            Self::Coptic => "Coptic",
            Self::Ethiopian => "Ethiopian",
            Self::Hebrew => "Hebrew",
            Self::Indian => "Indian national (Saka)",
            Self::Islamic => "Islamic (by rule)",
            Self::Japanese => "Japanese",
            Self::Julian => "Julian",
            Self::Persian => "Persian (Solar Hijri)",
            Self::UmmAlQura => "Islamic (Umm al-Qura, Saudi Arabia)",
        }
    }

    pub fn find(code: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|one| one.code() == code)
    }

    pub fn certainty(self) -> Certainty {
        match self {
            Self::Islamic => Certainty::Expected,
            Self::UmmAlQura => Certainty::Published,
            _ => Certainty::ByRule,
        }
    }

    fn algorithm(self) -> &'static dyn CalendarAlgorithm {
        match self {
            Self::Buddhist => &buddhist::Buddhist,
            Self::Coptic => &coptic::Coptic,
            Self::Ethiopian => &ethiopian::Ethiopian,
            Self::Hebrew => &hebrew::Hebrew,
            Self::Indian => &indian::Saka,
            Self::Islamic => &islamic::Tabular,
            Self::Japanese => &japanese::Japanese,
            Self::Julian => &julian::Julian,
            Self::Persian => &persian::Persian,
            Self::UmmAlQura => &islamic::UmmAlQura,
        }
    }

    pub fn months(self) -> u8 {
        self.algorithm().months()
    }

    /// The first and the last year that can be converted. Japanese years are counted here as in the common calendar.
    pub fn years(self) -> (i64, i64) {
        self.algorithm().years()
    }

    /// How this calendar writes a day.
    pub fn date_on(self, day: CivilDate) -> Result<NamedDate, CalendarError> {
        let date = self.algorithm().date_on(day.day_number());
        let (year, month, of_month) = date.ok_or(CalendarError::Time(TemporalError::OutOfRange))?;
        let (era, year) = match self {
            Self::Japanese => {
                let (name, first) =
                    era_of(day).ok_or(CalendarError::Time(TemporalError::OutOfRange))?;
                (Some(name), year - first + 1)
            }
            _ => (None, year),
        };
        Ok(NamedDate {
            system: self,
            era,
            year,
            month,
            day: of_month,
        })
    }

    /// The day that is written so, or nothing when this calendar has no such day.
    pub fn day(self, year: i64, month: u8, day: u8) -> Option<CivilDate> {
        let number = self.algorithm().day_number((year, month, day))?;
        CivilDate::from_day_number(number).ok()
    }

    /// The day in a year that is counted from the start of an era. It has to lie in that era.
    pub fn day_in_era(self, era: &str, year: i64, month: u8, day: u8) -> Option<CivilDate> {
        if self != Self::Japanese {
            return None;
        }
        let (name, first) = first_year_of(era)?;
        let found = self.day(year.checked_add(first - 1)?, month, day)?;
        era_of(found)
            .is_some_and(|(own, _)| own == name)
            .then_some(found)
    }

    /// Every time this day of a month comes in a year of the common calendar. A short year of the moon can come twice in it.
    pub fn days_in(self, year: u16, month: u8, day: u8) -> Vec<CivilDate> {
        let edges = [(1, 1), (12, 31)].map(|(month, day)| {
            let edge = CivilDate::new(year, month, day).ok()?;
            Some(self.algorithm().date_on(edge.day_number())?.0)
        });
        let (first, last) = self.years();
        let from = edges[0].unwrap_or(first);
        let until = match edges {
            [None, None] => return Vec::new(),
            [_, Some(until)] => until,
            [_, None] => last,
        };
        (from..=until)
            .filter_map(|own| self.day(own, month, day))
            .filter(|found| found.year() == year)
            .collect()
    }
}

impl NamedDate {
    /// The name of its month, such as Meskerem.
    pub fn month_name(&self) -> &'static str {
        // a Hebrew year without a leap month has one Adar
        let leap = match self.system {
            CalendarSystem::Hebrew => hebrew::is_leap(self.year),
            _ => true,
        };
        month_name(self.system, self.month, leap)
    }
}

impl std::fmt::Display for NamedDate {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} {} ", self.day, self.month_name())?;
        match self.era {
            Some(era) => write!(f, "{era} {}", self.year),
            None => write!(f, "{}", self.year),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::day;

    fn written(system: CalendarSystem, on: &str) -> String {
        system
            .date_on(day(on))
            .map_or_else(|error| error.code().to_owned(), |date| date.to_string())
    }

    #[test]
    fn one_day_is_written_in_every_calendar() {
        for (system, there) in [
            (CalendarSystem::Buddhist, "27 December 2569"),
            (CalendarSystem::Coptic, "18 Kiahk 1743"),
            (CalendarSystem::Ethiopian, "18 Tahsas 2019"),
            (CalendarSystem::Hebrew, "17 Tevet 5787"),
            (CalendarSystem::Indian, "6 Pausha 1948"),
            (CalendarSystem::Islamic, "17 Rajab 1448"),
            (CalendarSystem::Japanese, "27 December Reiwa 8"),
            (CalendarSystem::Julian, "14 December 2026"),
            (CalendarSystem::Persian, "6 Dey 1405"),
            (CalendarSystem::UmmAlQura, "18 Rajab 1448"),
        ] {
            assert_eq!(written(system, "2026-12-27"), there);
        }
    }

    #[test]
    fn new_years_that_everybody_knows_fall_on_their_day() {
        for (system, year, on) in [
            (CalendarSystem::Ethiopian, 2019, "2026-09-11"),
            (CalendarSystem::Ethiopian, 2016, "2023-09-12"),
            (CalendarSystem::Hebrew, 5787, "2026-09-12"),
            (CalendarSystem::Persian, 1405, "2026-03-21"),
            (CalendarSystem::Persian, 1403, "2024-03-20"),
            (CalendarSystem::Indian, 1946, "2024-03-21"),
            (CalendarSystem::UmmAlQura, 1448, "2026-06-16"),
            (CalendarSystem::Julian, 1918, "1918-01-14"),
        ] {
            assert_eq!(system.day(year, 1, 1), Some(day(on)), "{on}");
        }
    }

    #[test]
    fn every_day_comes_back_as_itself() {
        for system in CalendarSystem::ALL {
            let mut known = 0;
            for number in (-719_000..2_932_000).step_by(97) {
                let one = CivilDate::from_day_number(number).expect("a day");
                let Ok(date) = system.date_on(one) else {
                    continue;
                };
                known += 1;
                let back = match date.era {
                    Some(era) => system.day_in_era(era, date.year, date.month, date.day),
                    None => system.day(date.year, date.month, date.day),
                };
                assert_eq!(back, Some(one), "{system:?} {date}");
            }
            assert!(known > 100, "{system:?} {known}");
        }
    }

    #[test]
    fn a_day_the_calendar_does_not_have_is_refused() {
        // Adar I exists only in a leap year, and 5787 is one
        assert!(CalendarSystem::Hebrew.day(5787, 6, 1).is_some());
        assert_eq!(CalendarSystem::Hebrew.day(5788, 6, 1), None);
        assert_eq!(CalendarSystem::Ethiopian.day(2018, 13, 6), None);
        assert!(CalendarSystem::Ethiopian.day(2015, 13, 6).is_some());
        assert_eq!(CalendarSystem::UmmAlQura.day(1451, 1, 1), None);
        assert_eq!(CalendarSystem::Islamic.day(1448, 13, 1), None);
        assert_eq!(CalendarSystem::Coptic.day(1, 0, 1), None);
        // Heisei ended on 30 April of its year 31
        let japanese = CalendarSystem::Japanese;
        assert_eq!(
            japanese.day_in_era("Heisei", 31, 4, 30),
            Some(day("2019-04-30"))
        );
        assert_eq!(japanese.day_in_era("Heisei", 31, 5, 1), None);
        assert_eq!(
            japanese.day_in_era("Reiwa", 1, 5, 1),
            Some(day("2019-05-01"))
        );
        assert_eq!(japanese.day_in_era("Edo", 1, 5, 1), None);
        assert_eq!(
            written(CalendarSystem::Buddhist, "1940-12-31"),
            "calendar.time"
        );
    }

    #[test]
    fn a_day_of_the_moon_can_come_twice_in_a_year_or_not_at_all() {
        let days = |system: CalendarSystem, year, month, of| {
            let days = system.days_in(year, month, of).into_iter();
            days.map(|one| one.to_string()).collect::<Vec<_>>()
        };
        // the end of Ramadan
        assert_eq!(days(CalendarSystem::UmmAlQura, 2026, 10, 1), ["2026-03-20"]);
        assert_eq!(days(CalendarSystem::Islamic, 2033, 10, 1).len(), 2);
        // the published years stop in 2029
        assert_eq!(days(CalendarSystem::UmmAlQura, 2029, 1, 1).len(), 0);
        assert_eq!(days(CalendarSystem::UmmAlQura, 2029, 10, 1), ["2029-02-14"]);
        assert_eq!(days(CalendarSystem::UmmAlQura, 2035, 10, 1).len(), 0);
        assert_eq!(days(CalendarSystem::Ethiopian, 2027, 1, 1), ["2027-09-12"]);
        // Tevet of one year can be missing from a common year and come twice in the next
        assert_eq!(days(CalendarSystem::Hebrew, 2028, 6, 1).len(), 0);
    }
}
