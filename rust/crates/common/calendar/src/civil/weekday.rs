//! The days of the week.

use vimbai_common::temporal::CivilDate;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Weekday {
    Monday,
    Tuesday,
    Wednesday,
    Thursday,
    Friday,
    Saturday,
    Sunday,
}

impl Weekday {
    /// From Monday to Sunday. Which day a week starts on where somebody lives is not decided here.
    pub const ALL: [Self; 7] = [
        Self::Monday,
        Self::Tuesday,
        Self::Wednesday,
        Self::Thursday,
        Self::Friday,
        Self::Saturday,
        Self::Sunday,
    ];

    pub fn of(day: CivilDate) -> Self {
        // 1970-01-01 was a Thursday
        let after_monday = (day.day_number() + 3).rem_euclid(7);
        Self::ALL[usize::try_from(after_monday).unwrap_or(0)]
    }

    /// 1 for Monday to 7 for Sunday, as ISO 8601 counts.
    pub fn number(self) -> u8 {
        self as u8 + 1
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Monday => "Monday",
            Self::Tuesday => "Tuesday",
            Self::Wednesday => "Wednesday",
            Self::Thursday => "Thursday",
            Self::Friday => "Friday",
            Self::Saturday => "Saturday",
            Self::Sunday => "Sunday",
        }
    }

    /// Reads the name, in capitals or not.
    pub fn read(name: &str) -> Option<Self> {
        let name = name.trim();
        Self::ALL
            .into_iter()
            .find(|one| one.name().eq_ignore_ascii_case(name))
    }

    /// Days to go from this weekday to the next `other`: none when they are the same.
    pub fn days_to(self, other: Self) -> i64 {
        (i64::from(other.number()) - i64::from(self.number())).rem_euclid(7)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::day;

    #[test]
    fn known_days_have_their_weekday() {
        for (date, name) in [
            ("1970-01-01", "Thursday"),
            ("1969-07-20", "Sunday"),
            ("2000-02-29", "Tuesday"),
            ("2026-12-27", "Sunday"),
            ("0001-01-01", "Monday"),
            ("9999-12-31", "Friday"),
        ] {
            assert_eq!(Weekday::of(day(date)).name(), name, "{date}");
        }
    }

    #[test]
    fn a_weekday_is_read_by_its_whole_name() {
        for one in Weekday::ALL {
            assert_eq!(Weekday::read(&one.name().to_lowercase()), Some(one));
        }
        assert_eq!(Weekday::read("Mon"), None);
    }

    #[test]
    fn days_to_another_weekday_are_never_more_than_six() {
        assert_eq!(Weekday::Friday.days_to(Weekday::Monday), 3);
        assert_eq!(Weekday::Monday.days_to(Weekday::Friday), 4);
        assert_eq!(Weekday::Sunday.days_to(Weekday::Sunday), 0);
    }
}
