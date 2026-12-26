//! How many digits to keep, and how to round to them.

use std::num::NonZeroU32;

use crate::numeric::rounding::RoundingMode;

/// The number of significant digits wanted and the rounding to use. The first digit that is not zero is the first that
/// counts, so four digits of `0.00123456` are `0.001235`.
///
/// It is always passed in. There is no default and no setting shared between callers. For a number of decimal places use
/// [`QuantizationPolicy`](crate::numeric::rounding::QuantizationPolicy); for how much work is allowed use
/// [`WorkBudget`](crate::validation::WorkBudget).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PrecisionContext {
    pub digits: NonZeroU32,
    pub rounding: RoundingMode,
}
