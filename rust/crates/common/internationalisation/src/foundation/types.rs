//! An exact number as text, the only form of number this crate takes or gives.

use std::fmt;

use crate::InternationalisationError;

/// A number written with digits, an optional minus and an optional `.`, such as `-1234.500`. Every digit is kept as given; there is no
/// floating point, so 123456789012345678901.550001 stays exactly that.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Figure {
    negative: bool,
    whole: String,
    fraction: String,
}

impl Figure {
    pub fn read(text: &str) -> Result<Self, InternationalisationError> {
        let refuse = || InternationalisationError::Unreadable {
            what: "a number written like -1234.50",
            said: text.to_owned(),
        };
        let (negative, rest) = match text.strip_prefix('-') {
            Some(rest) => (true, rest),
            None => (false, text),
        };
        let (whole, fraction) = rest.split_once('.').unwrap_or((rest, ""));
        let digits = |part: &str| part.chars().all(|c| c.is_ascii_digit());
        if whole.is_empty()
            || !digits(whole)
            || !digits(fraction)
            || (rest.contains('.') && fraction.is_empty())
        {
            return Err(refuse());
        }
        Ok(Self::of(negative, whole, fraction))
    }

    pub(crate) fn of(negative: bool, whole: &str, fraction: &str) -> Self {
        let whole = whole.trim_start_matches('0');
        let whole = if whole.is_empty() { "0" } else { whole };
        let zero = whole == "0" && fraction.chars().all(|c| c == '0');
        Self {
            negative: negative && !zero,
            whole: whole.to_owned(),
            fraction: fraction.to_owned(),
        }
    }

    pub fn is_negative(&self) -> bool {
        self.negative
    }

    pub fn whole(&self) -> &str {
        &self.whole
    }

    pub fn fraction(&self) -> &str {
        &self.fraction
    }

    /// The same number written with no more decimal places than it needs. `1.500` and `1.5` are the same number.
    pub fn same_number(&self, other: &Self) -> bool {
        self.negative == other.negative
            && self.whole == other.whole
            && self.fraction.trim_end_matches('0') == other.fraction.trim_end_matches('0')
    }
}

impl fmt::Display for Figure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.negative {
            write!(f, "-")?;
        }
        write!(f, "{}", self.whole)?;
        if !self.fraction.is_empty() {
            write!(f, ".{}", self.fraction)?;
        }
        Ok(())
    }
}
