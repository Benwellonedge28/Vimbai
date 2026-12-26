//! The number of decimal places.

use crate::errors::ArithmeticError;

/// Decimal places. `2` is hundredths. Below zero counts places to the left: `-3` is thousands.
///
/// The range is that of an `i32`. Two thousand million places is more digits than any amount can be written with; the limit
/// is there so that adding two scales cannot overflow.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Scale(i32);

impl Scale {
    /// Whole numbers.
    pub const WHOLE: Scale = Scale(0);

    pub const fn new(places: i32) -> Self {
        Scale(places)
    }

    pub fn try_from_i64(places: i64) -> Result<Self, ArithmeticError> {
        i32::try_from(places)
            .map(Scale)
            .map_err(|_| ArithmeticError::Overflow)
    }

    pub fn get(self) -> i32 {
        self.0
    }

    /// The scale of a product, whose places are those of both factors.
    pub fn plus(self, other: Scale) -> Result<Self, ArithmeticError> {
        self.0
            .checked_add(other.0)
            .map(Scale)
            .ok_or(ArithmeticError::Overflow)
    }

    /// The scale after moving the point `other` places to the right.
    pub fn minus(self, other: Scale) -> Result<Self, ArithmeticError> {
        self.0
            .checked_sub(other.0)
            .map(Scale)
            .ok_or(ArithmeticError::Overflow)
    }

    /// How many places apart two scales are.
    pub fn distance(self, other: Scale) -> u64 {
        u64::from(self.0.abs_diff(other.0))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_scale_past_the_end_is_refused() {
        let last = Scale::new(i32::MAX);
        assert_eq!(Scale::try_from_i64(i64::from(i32::MAX)), Ok(last));
        for places in [i64::from(i32::MAX) + 1, i64::MIN] {
            assert_eq!(Scale::try_from_i64(places), Err(ArithmeticError::Overflow));
        }
        assert_eq!(Scale::new(-2).minus(last), Err(ArithmeticError::Overflow));
        assert_eq!(last.plus(Scale::new(1)), Err(ArithmeticError::Overflow));
        assert_eq!(Scale::new(2).plus(Scale::new(3)), Ok(Scale::new(5)));
        assert_eq!(
            last.distance(Scale::new(i32::MIN)),
            u64::from(u32::MAX),
            "the widest distance there is"
        );
    }
}
