//! Which moment a time on the wall is.

use vimbai_common::temporal::{Duration, Instant, LocalMoment, UtcOffset};

use super::timezone::SECOND;
use super::TimeZone;
use crate::CalendarError;

/// When clocks go back an hour comes twice, and when they go forward an hour never comes. Nobody chooses here for the caller.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Local {
    Once(Instant),
    Twice(Instant, Instant),
    /// The clocks jumped over it at this moment.
    Never {
        jump: Instant,
    },
}

impl TimeZone {
    pub fn resolve(&self, wall: LocalMoment) -> Result<Local, CalendarError> {
        let written = wall.at(UtcOffset::UTC)?;
        let nanoseconds = written.unix_nanoseconds();
        let ahead = |offset: i64| i128::from(offset) * SECOND;
        let mut found = Vec::new();
        let mut jump = None;
        let changes = self.changes(wall.date().year().saturating_add(1).min(9999));
        let first_offset = changes.first().map(|change| change.0);
        let mut from = None;
        let mut offset = match first_offset {
            Some(offset) => offset,
            None => self.offset_at(written)?,
        };
        for (before, at, after) in changes {
            let at = i128::from(at) * SECOND;
            // on the wall the change comes at one time and leaves at another
            if (at + ahead(before)..at + ahead(after)).contains(&nanoseconds) {
                jump = Some(Instant::from_unix_nanoseconds(at)?);
            }
            let moment = nanoseconds - ahead(offset);
            if from.is_none_or(|from| moment >= from) && moment < at {
                found.push(moment);
            }
            (from, offset) = (Some(at), after);
        }
        let moment = nanoseconds - ahead(offset);
        if from.is_none_or(|from| moment >= from) {
            found.push(moment);
        }
        let at = |moment: i128| written.plus(Duration::from_nanoseconds(moment - nanoseconds));
        Ok(match (found.first(), found.get(1), jump) {
            (Some(first), Some(second), _) => Local::Twice(at(*first)?, at(*second)?),
            (Some(first), None, _) => Local::Once(at(*first)?),
            (None, _, Some(jump)) => Local::Never { jump },
            (None, _, None) => {
                return Err(CalendarError::Definition("this time cannot be found"));
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::day;
    use vimbai_common::temporal::read_moment;

    #[test]
    fn an_hour_can_come_twice_or_never() {
        let moment = |text: &str| {
            read_moment(text)
                .and_then(|one| one.instant())
                .expect("a moment")
        };
        let new_york = TimeZone::find("America/New_York").expect("a zone");
        let at = |date: &str, hour| {
            let wall = LocalMoment::new(day(date), (hour, 30, 0), 0).expect("a time");
            new_york.resolve(wall).expect("an answer")
        };
        assert_eq!(
            at("2026-07-01", 12),
            Local::Once(moment("2026-07-01T16:30:00Z"))
        );
        assert_eq!(
            at("2026-11-01", 1),
            Local::Twice(
                moment("2026-11-01T05:30:00Z"),
                moment("2026-11-01T06:30:00Z")
            )
        );
        assert_eq!(
            at("2026-03-08", 2),
            Local::Never {
                jump: moment("2026-03-08T07:00:00Z")
            }
        );
        let utc = TimeZone::find("Etc/UTC").expect("a zone");
        let wall = LocalMoment::new(day("2026-07-01"), (0, 0, 0), 0).expect("a time");
        assert_eq!(
            utc.resolve(wall),
            Ok(Local::Once(moment("2026-07-01T00:00:00Z")))
        );
    }
}
