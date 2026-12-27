//! The words of the database: a rule, an era of a zone, and a point in time as they write it.
//!
//! Names of months and weekdays are cut as short as they can be without meaning two.

use vimbai_common::temporal::{days_in_month, CivilDate};

const MONTHS: [&str; 12] = [
    "january",
    "february",
    "march",
    "april",
    "may",
    "june",
    "july",
    "august",
    "september",
    "october",
    "november",
    "december",
];
const WEEKDAYS: [&str; 7] = [
    "monday",
    "tuesday",
    "wednesday",
    "thursday",
    "friday",
    "saturday",
    "sunday",
];

/// Which clock a time is read from.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Clock {
    /// The clock on the wall.
    Wall,
    /// The wall without summer time.
    Standard,
    Universal,
}

#[derive(Clone, Copy)]
enum On {
    Day(u8),
    Last(usize),
    NotBefore(usize, u8),
    NotAfter(usize, u8),
}

/// A day of a month and a time, without its year.
#[derive(Clone, Copy)]
pub(super) struct Point {
    month: u8,
    on: On,
    seconds: i64,
    pub(super) clock: Clock,
}

pub(super) struct Rule {
    pub(super) first: u16,
    pub(super) last: u16,
    pub(super) at: Point,
    pub(super) save: i64,
}

pub(super) enum Saving<'a> {
    Fixed(i64),
    Named(&'a str),
}

/// A stretch of time in which a zone had one standard offset.
pub(super) struct Era<'a> {
    pub(super) standard: i64,
    pub(super) saving: Saving<'a>,
    /// Nothing for the present one.
    pub(super) until: Option<(u16, Point)>,
}

fn place(word: &str, names: &[&str]) -> Option<usize> {
    let word = word.to_ascii_lowercase();
    let mut fits = names
        .iter()
        .enumerate()
        .filter(|(_, name)| name.starts_with(&word));
    match (fits.next(), fits.next()) {
        (Some((place, _)), None) => Some(place),
        _ => None,
    }
}

/// `-1:30:15` in seconds. A dash alone is nothing.
fn seconds(word: &str) -> Option<i64> {
    let (sign, digits) = match word.strip_prefix('-') {
        Some("") => return Some(0),
        Some(digits) => (-1, digits),
        None => (1, word),
    };
    let mut total = 0;
    let mut unit = 3_600;
    for part in digits.split(':') {
        total += part.parse::<i64>().ok()? * unit;
        unit /= 60;
    }
    Some(sign * total)
}

impl On {
    fn read(word: &str) -> Option<Self> {
        let near = |mark: &str| {
            let (weekday, day) = word.split_once(mark)?;
            Some((place(weekday, &WEEKDAYS)?, day.parse().ok()?))
        };
        if let Some(weekday) = word.strip_prefix("last") {
            return Some(Self::Last(place(weekday, &WEEKDAYS)?));
        }
        if let Some((weekday, day)) = near(">=") {
            return Some(Self::NotBefore(weekday, day));
        }
        if let Some((weekday, day)) = near("<=") {
            return Some(Self::NotAfter(weekday, day));
        }
        word.parse().ok().map(Self::Day)
    }
}

impl Point {
    fn read(words: &[&str]) -> Option<Self> {
        let word = |place: usize, usual| words.get(place).copied().unwrap_or(usual);
        let time = word(2, "0");
        let clock = match time.chars().last() {
            Some('s') => Clock::Standard,
            Some('u' | 'g' | 'z') => Clock::Universal,
            _ => Clock::Wall,
        };
        Some(Self {
            month: u8::try_from(place(word(0, "january"), &MONTHS)? + 1).ok()?,
            on: On::read(word(1, "1"))?,
            seconds: seconds(time.trim_end_matches(|sign: char| sign.is_ascii_lowercase()))?,
            clock,
        })
    }

    /// Seconds since 1970 on its own clock.
    pub(super) fn in_year(self, year: u16) -> Option<i64> {
        let start = |day: u8| {
            CivilDate::new(year, self.month, day)
                .ok()
                .map(CivilDate::day_number)
        };
        // 1 January 1970 was a Thursday, the fourth from Monday
        let weekday = |number: i64| (number + 3).rem_euclid(7);
        let wanted = |place: usize| i64::try_from(place).ok();
        let day = match self.on {
            On::Day(day) => start(day)?,
            On::Last(place) => {
                let last = start(days_in_month(year, self.month).ok()?)?;
                last - (weekday(last) - wanted(place)?).rem_euclid(7)
            }
            On::NotBefore(place, day) => {
                let first = start(day)?;
                first + (wanted(place)? - weekday(first)).rem_euclid(7)
            }
            On::NotAfter(place, day) => {
                let last = start(day)?;
                last - (weekday(last) - wanted(place)?).rem_euclid(7)
            }
        };
        Some(day * 86_400 + self.seconds)
    }
}

impl Rule {
    /// What follows the name of a rule: `1916 o - Jun 14 23s 1 S`.
    pub(super) fn read(line: &str) -> Option<Self> {
        let words: Vec<_> = line.split(' ').collect();
        let [first, last, _, month, on, at, save, ..] = words[..] else {
            return None;
        };
        let first = first.parse().ok()?;
        let last = match last {
            "o" => first,
            "ma" => 9999,
            year => year.parse().ok()?,
        };
        Some(Self {
            first,
            last,
            at: Point::read(&[month, on, at])?,
            save: seconds(save.trim_end_matches(['s', 'd']))?,
        })
    }
}

impl<'a> Era<'a> {
    /// `-0:25:21 1 IST 1916 O 1 2s`.
    pub(super) fn read(line: &'a str) -> Option<Self> {
        let words: Vec<_> = line.split(' ').collect();
        let (standard, saving) = (seconds(words.first()?)?, *words.get(1)?);
        let is_number = |sign: char| sign == '-' || sign.is_ascii_digit();
        let until = match words.get(3) {
            None => None,
            Some(year) => Some((year.parse().ok()?, Point::read(&words[4..])?)),
        };
        Some(Self {
            standard,
            saving: if saving.starts_with(is_number) {
                Saving::Fixed(seconds(saving.trim_end_matches(['s', 'd']))?)
            } else {
                Saving::Named(saving)
            },
            until,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn days_and_times_are_read_as_the_database_writes_them() {
        let day = |word: &str, year| {
            let point = Point::read(&["O", word, "0"]).expect("a point");
            let seconds = point.in_year(year).expect("a day");
            CivilDate::from_day_number(seconds / 86_400)
                .expect("a day")
                .to_string()
        };
        assert_eq!(day("lastSu", 2026), "2026-10-25");
        assert_eq!(day("Su>=1", 2026), "2026-10-04");
        assert_eq!(day("Su>=25", 2026), "2026-10-25");
        // the next one can be in the next month
        assert_eq!(day("F>=31", 2026), "2026-11-06");
        assert_eq!(day("Sa<=7", 2026), "2026-10-03");
        assert_eq!(day("7", 2026), "2026-10-07");
        assert_eq!(seconds("-0:25:21"), Some(-1_521));
        assert_eq!(seconds("24"), Some(86_400));
        assert_eq!(seconds("-"), Some(0));
        assert_eq!(seconds("one"), None);
        // J can be January, June or July
        assert!(Point::read(&["J", "1", "0"]).is_none());
        assert!(Rule::read("1916 o -").is_none());
    }
}
