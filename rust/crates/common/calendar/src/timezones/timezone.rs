//! One time zone, such as `Africa/Harare`.

use vimbai_common::temporal::{CivilDate, Duration, Instant, LocalMoment};

use super::iana::{canonical, find, Table};
use super::Local;
use crate::CalendarError;

pub(super) const SECOND: i128 = 1_000_000_000;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TimeZone {
    name: &'static str,
    table: Table,
}

impl TimeZone {
    /// By the name it has in the database, in small or capital letters.
    pub fn find(name: &str) -> Result<Self, CalendarError> {
        let unknown = || CalendarError::Unreadable(name.to_owned());
        Ok(Self {
            name: canonical(name).ok_or_else(unknown)?,
            table: find(name)?,
        })
    }

    pub fn name(&self) -> &'static str {
        self.name
    }

    /// The offset before each change around a moment, the moment of the change, and the offset after it.
    pub(super) fn changes(&self, last_year: u16) -> Vec<(i64, i64, i64)> {
        let (mut before, changes) = self.table.until(last_year);
        let mut all = Vec::with_capacity(changes.len());
        for change in changes {
            all.push((before, change.at, change.offset));
            before = change.offset;
        }
        all
    }

    /// How many seconds its clocks are ahead of universal time at a moment, or behind when below nothing.
    pub fn offset_at(&self, moment: Instant) -> Result<i64, CalendarError> {
        let seconds =
            i64::try_from(moment.unix_nanoseconds().div_euclid(SECOND)).unwrap_or(i64::MAX);
        // a change on New Year's Eve can already be in the next year here
        let year = CivilDate::from_day_number(seconds.div_euclid(86_400))?.year();
        let (before_all, changes) = self.table.until(year.saturating_add(1).min(9999));
        let last = changes.iter().rev().find(|change| change.at <= seconds);
        Ok(last.map_or(before_all, |change| change.offset))
    }

    /// The date and time on its clocks, as if they were universal time.
    fn on_the_clock(&self, moment: Instant) -> Result<Instant, CalendarError> {
        let offset = i128::from(self.offset_at(moment)?) * SECOND;
        Ok(moment.plus(Duration::from_nanoseconds(offset))?)
    }

    /// The day it is there.
    pub fn day_at(&self, moment: Instant) -> Result<CivilDate, CalendarError> {
        let local = self.on_the_clock(moment)?.unix_nanoseconds();
        let day = local.div_euclid(86_400 * SECOND);
        let day = i64::try_from(day).unwrap_or(i64::MAX);
        Ok(CivilDate::from_day_number(day)?)
    }

    /// The time on its clocks, such as `14:05:09`.
    pub fn time_at(&self, moment: Instant) -> Result<String, CalendarError> {
        let written = self.on_the_clock(moment)?.to_string();
        Ok(written.get(11..19).unwrap_or_default().to_owned())
    }

    /// The first moment of a day there. It is midnight, unless the clocks jump over midnight.
    pub fn start_of(&self, day: CivilDate) -> Result<Instant, CalendarError> {
        let midnight = LocalMoment::new(day, (0, 0, 0), 0)?;
        Ok(match self.resolve(midnight)? {
            Local::Once(moment) | Local::Twice(moment, _) => moment,
            Local::Never { jump } => jump,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::day;
    use vimbai_common::temporal::read_moment;

    fn moment(text: &str) -> Instant {
        read_moment(text)
            .and_then(|one| one.instant())
            .expect("a moment")
    }

    fn clock(zone: &str, at: &str) -> String {
        let zone = TimeZone::find(zone).expect("a zone");
        let (day, time) = (zone.day_at(moment(at)), zone.time_at(moment(at)));
        format!("{} {}", day.expect("a day"), time.expect("a time"))
    }

    #[test]
    fn one_moment_is_another_day_in_another_place() {
        let new_year = "2026-12-31T22:30:00Z";
        for (zone, there) in [
            ("Africa/Harare", "2027-01-01 00:30:00"),
            ("Europe/London", "2026-12-31 22:30:00"),
            ("America/New_York", "2026-12-31 17:30:00"),
            ("Asia/Kolkata", "2027-01-01 04:00:00"),
            ("Asia/Kathmandu", "2027-01-01 04:15:00"),
            ("Etc/UTC", "2026-12-31 22:30:00"),
        ] {
            assert_eq!(clock(zone, new_year), there, "{zone}");
        }
    }

    #[test]
    fn summer_time_begins_and_ends_when_the_rules_say() {
        for (zone, at, there) in [
            (
                "Europe/London",
                "2026-03-29T00:59:59Z",
                "2026-03-29 00:59:59",
            ),
            (
                "Europe/London",
                "2026-03-29T01:00:00Z",
                "2026-03-29 02:00:00",
            ),
            (
                "America/New_York",
                "2026-11-01T05:59:59Z",
                "2026-11-01 01:59:59",
            ),
            (
                "America/New_York",
                "2026-11-01T06:00:00Z",
                "2026-11-01 01:00:00",
            ),
            // the south has its summer over New Year
            (
                "Australia/Sydney",
                "2027-01-01T00:00:00Z",
                "2027-01-01 11:00:00",
            ),
            (
                "Australia/Lord_Howe",
                "2026-07-01T00:00:00Z",
                "2026-07-01 10:30:00",
            ),
            // before there was a standard time, a town had the time of its own sun
            (
                "Africa/Harare",
                "1900-01-01T00:00:00Z",
                "1900-01-01 02:10:18",
            ),
        ] {
            assert_eq!(clock(zone, at), there, "{zone} {at}");
        }
    }

    #[test]
    fn a_day_starts_at_midnight_unless_the_clocks_jump_over_it() {
        for (zone, on, starts) in [
            ("Africa/Harare", "2027-01-01", "2026-12-31T22:00:00Z"),
            ("America/New_York", "2027-01-01", "2027-01-01T05:00:00Z"),
            // in Beirut the clocks go from midnight to one
            ("Asia/Beirut", "2026-03-29", "2026-03-28T22:00:00Z"),
            // in Havana they go back at one, so midnight comes twice
            ("America/Havana", "2026-11-01", "2026-11-01T04:00:00Z"),
            // Samoa had no 30 December 2011
            ("Pacific/Apia", "2011-12-30", "2011-12-30T10:00:00Z"),
            ("Pacific/Apia", "2011-12-31", "2011-12-30T10:00:00Z"),
        ] {
            let zone = TimeZone::find(zone).expect("a zone");
            assert_eq!(zone.start_of(day(on)), Ok(moment(starts)), "{on}");
        }
    }

    #[test]
    fn a_zone_is_found_by_any_of_its_names() {
        let old = TimeZone::find("asia/calcutta").expect("a zone");
        assert_eq!(old.name(), "Asia/Calcutta");
        let now = moment("2026-12-27T00:00:00Z");
        assert_eq!(old.offset_at(now), Ok(19_800));
        assert!(TimeZone::find("Harare").is_err());
        let last = moment("9999-12-31T12:00:00Z");
        let london = TimeZone::find("Europe/London").expect("a zone");
        assert_eq!(london.offset_at(last), Ok(0));
        let kiritimati = TimeZone::find("Pacific/Kiritimati").expect("a zone");
        assert!(kiritimati.day_at(last).is_err(), "there is no year 10000");
    }
}
