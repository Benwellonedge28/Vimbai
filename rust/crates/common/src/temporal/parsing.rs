//! Reading dates and moments from text.

use super::{CivilDate, Instant, LocalMoment, UtcOffset};
use crate::errors::{CommonError, RepresentationError, TemporalError, ValidationError};

/// A moment as it was written: the clock time, the offset if one was given, and how finely the seconds were stated.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WrittenMoment {
    pub local: LocalMoment,
    pub offset: Option<UtcOffset>,
    /// Digits after the point of the seconds. `.500` and `.5` are one moment, but were stated differently.
    pub fraction_digits: u8,
}

impl WrittenMoment {
    /// The moment meant. Without an offset it is not known, and neither UTC nor the zone of this computer is assumed.
    pub fn instant(&self) -> Result<Instant, CommonError> {
        let offset = self.offset.ok_or(ValidationError::Missing)?;
        Ok(self.local.at(offset)?)
    }
}

/// `2026-01-31` and nothing else. `31/01/2026` is refused: in some countries `02/01/2026` is January and in others February.
pub fn read_date(text: &str) -> Result<CivilDate, CommonError> {
    let mut rest = text;
    let date = date(&mut rest)?;
    finished(rest)?;
    Ok(date)
}

/// `2026-01-31T08:30:00`, then a fraction of a second if there is one, then `Z`, an offset such as `+02:00`, or nothing.
pub fn read_moment(text: &str) -> Result<WrittenMoment, CommonError> {
    let mut rest = text;
    let date = date(&mut rest)?;
    skip(&mut rest, "T")?;
    let hour = two(&mut rest)?;
    skip(&mut rest, ":")?;
    let minute = two(&mut rest)?;
    skip(&mut rest, ":")?;
    let second = two(&mut rest)?;
    let (nanosecond, fraction_digits) = fraction(&mut rest)?;
    let local = LocalMoment::new(date, (hour, minute, second), nanosecond)?;
    let offset = offset(&mut rest)?;
    finished(rest)?;
    Ok(WrittenMoment {
        local,
        offset,
        fraction_digits,
    })
}

fn date(rest: &mut &str) -> Result<CivilDate, CommonError> {
    let century = two(rest)?;
    let year = u16::from(century) * 100 + u16::from(two(rest)?);
    skip(rest, "-")?;
    let month = two(rest)?;
    skip(rest, "-")?;
    Ok(CivilDate::new(year, month, two(rest)?)?)
}

fn fraction(rest: &mut &str) -> Result<(u32, u8), CommonError> {
    let Some(after) = rest.strip_prefix('.') else {
        return Ok((0, 0));
    };
    let length = after.bytes().take_while(u8::is_ascii_digit).count();
    let (digits, behind) = after.split_at(length);
    if digits.is_empty() {
        return Err(RepresentationError::Malformed.into());
    }
    // more than nine digits cannot be held, and cutting them off would change the moment
    if length > 9 {
        return Err(TemporalError::OutOfRange.into());
    }
    *rest = behind;
    let nanosecond = format!("{digits:0<9}")
        .parse()
        .map_err(|_| RepresentationError::Malformed)?;
    Ok((nanosecond, digits.len() as u8))
}

fn offset(rest: &mut &str) -> Result<Option<UtcOffset>, CommonError> {
    if rest.is_empty() {
        return Ok(None);
    }
    if skip(rest, "Z").is_ok() {
        return Ok(Some(UtcOffset::UTC));
    }
    let sign = if skip(rest, "-").is_ok() { -1 } else { 1 };
    if sign == 1 {
        skip(rest, "+")?;
    }
    let hours = i16::from(two(rest)?);
    skip(rest, ":")?;
    let minutes = i16::from(two(rest)?);
    // by convention -00:00 says that the offset is not known, which is not the same as zero
    if minutes > 59 || (sign == -1 && hours == 0 && minutes == 0) {
        return Err(TemporalError::InvalidOffset.into());
    }
    Ok(Some(UtcOffset::from_minutes(
        sign * (hours * 60 + minutes),
    )?))
}

fn two(rest: &mut &str) -> Result<u8, RepresentationError> {
    match rest.as_bytes() {
        [a @ b'0'..=b'9', b @ b'0'..=b'9', ..] => {
            *rest = &rest[2..];
            Ok((a - b'0') * 10 + (b - b'0'))
        }
        _ => Err(RepresentationError::Malformed),
    }
}

fn skip(rest: &mut &str, expected: &str) -> Result<(), RepresentationError> {
    *rest = rest
        .strip_prefix(expected)
        .ok_or(RepresentationError::Malformed)?;
    Ok(())
}

fn finished(rest: &str) -> Result<(), RepresentationError> {
    if rest.is_empty() {
        Ok(())
    } else {
        Err(RepresentationError::Malformed)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_time_without_an_offset_is_read_but_is_not_a_moment() {
        let written = read_moment("2026-01-31T08:30:00").expect("read");
        assert_eq!(written.offset, None);
        assert_eq!(written.instant(), Err(ValidationError::Missing.into()));
        let with = read_moment("2026-01-31T08:30:00+02:00").expect("read");
        assert_eq!(with.local, written.local);
        let instant = with.instant().expect("a moment");
        assert_eq!(instant.to_string(), "2026-01-31T06:30:00Z");
    }

    #[test]
    fn how_finely_it_was_stated_is_kept() {
        let half = read_moment("2026-01-31T08:30:00.5Z").expect("read");
        let milli = read_moment("2026-01-31T08:30:00.500Z").expect("read");
        assert_eq!(half.instant(), milli.instant());
        assert_eq!((half.fraction_digits, milli.fraction_digits), (1, 3));
        assert_eq!(
            read_moment("2026-01-31T08:30:00.0000000001Z"),
            Err(TemporalError::OutOfRange.into())
        );
    }

    #[test]
    fn other_ways_of_writing_are_refused_and_not_guessed_at() {
        for wrong in [
            "",
            "31/01/2026",
            "2026-1-31",
            "20260131",
            "2026-01-31 ",
            "+026-01-31",
        ] {
            let refused = Err(RepresentationError::Malformed.into());
            assert_eq!(read_date(wrong), refused, "{wrong}");
        }
        for wrong in [
            "2026-01-31",
            "2026-01-31 08:30:00Z",
            "2026-01-31T08:30Z",
            "2026-01-31T08:30:00.Z",
            "2026-01-31T08:30:00z",
            "2026-01-31T08:30:00+0200",
            "2026-01-31T08:30:00+02:00Z",
            "2026-01-31T08:30:00é",
        ] {
            let refused = Err(RepresentationError::Malformed.into());
            assert_eq!(read_moment(wrong), refused, "{wrong}");
        }
        assert_eq!(
            read_date("2026-02-31"),
            Err(TemporalError::InvalidDate.into())
        );
        for wrong in ["-00:00", "+24:00", "+02:60"] {
            assert_eq!(
                read_moment(&format!("2026-01-31T08:30:00{wrong}")),
                Err(TemporalError::InvalidOffset.into())
            );
        }
    }
}
