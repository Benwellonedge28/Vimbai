//! The seven ways to round.

use std::cmp::Ordering;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

use crate::errors::CompatibilityError;

/// What to do with a value that lies between two steps.
///
/// `HalfUp` and `HalfDown` treat a negative amount as the mirror of the positive one: half up takes -2.5 to -3.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum RoundingMode {
    /// To the nearest; a tie goes to the even step. Also called bankers' rounding.
    HalfEven,
    /// To the nearest; a tie goes away from zero.
    HalfUp,
    /// To the nearest; a tie goes toward zero.
    HalfDown,
    TowardZero,
    AwayFromZero,
    TowardPositive,
    TowardNegative,
}

impl RoundingMode {
    pub const ALL: [RoundingMode; 7] = [
        RoundingMode::HalfEven,
        RoundingMode::HalfUp,
        RoundingMode::HalfDown,
        RoundingMode::TowardZero,
        RoundingMode::AwayFromZero,
        RoundingMode::TowardPositive,
        RoundingMode::TowardNegative,
    ];

    /// The fixed name that is stored with a result.
    pub fn code(self) -> &'static str {
        match self {
            RoundingMode::HalfEven => "half_even",
            RoundingMode::HalfUp => "half_up",
            RoundingMode::HalfDown => "half_down",
            RoundingMode::TowardZero => "toward_zero",
            RoundingMode::AwayFromZero => "away_from_zero",
            RoundingMode::TowardPositive => "toward_positive",
            RoundingMode::TowardNegative => "toward_negative",
        }
    }

    /// Read a name back. An unknown one is refused; there is no usual mode to fall back on.
    pub fn from_code(code: &str) -> Result<Self, CompatibilityError> {
        Self::ALL
            .into_iter()
            .find(|mode| mode.code() == code)
            .ok_or(CompatibilityError::UnsupportedCapability)
    }

    /// Whether to take the step further from zero. `half` compares what is left over with half a step; it is asked only when
    /// something is left over.
    pub(crate) fn steps_away(self, negative: bool, nearer_is_odd: bool, half: Ordering) -> bool {
        match self {
            RoundingMode::HalfEven => half.is_gt() || (half.is_eq() && nearer_is_odd),
            RoundingMode::HalfUp => half.is_ge(),
            RoundingMode::HalfDown => half.is_gt(),
            RoundingMode::TowardZero => false,
            RoundingMode::AwayFromZero => true,
            RoundingMode::TowardPositive => !negative,
            RoundingMode::TowardNegative => negative,
        }
    }
}

impl Serialize for RoundingMode {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.code())
    }
}

impl<'de> Deserialize<'de> for RoundingMode {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let code = String::deserialize(deserializer)?;
        RoundingMode::from_code(&code).map_err(serde::de::Error::custom)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_mode_reads_back_and_an_unknown_one_is_refused() {
        for mode in RoundingMode::ALL {
            let written = serde_json::to_string(&mode).expect("json");
            assert_eq!(
                serde_json::from_str::<RoundingMode>(&written).expect("reads back"),
                mode
            );
        }
        for unknown in ["", "HALF_EVEN", "bankers", "nearest"] {
            assert_eq!(
                RoundingMode::from_code(unknown),
                Err(CompatibilityError::UnsupportedCapability)
            );
        }
    }
}
