//! What an amount would lose in a place that cannot hold everything, such as a bank file or a database column.

use bigdecimal::num_bigint::BigInt;
use bigdecimal::num_traits::One;

use crate::errors::{CommonError, ConversionError};
use crate::monetary::validation::fits_places;
use crate::numeric::decimal::{compare_decimal, Decimal};
use crate::numeric::precision::Scale;
use crate::validation::WorkBudget;
use crate::Money;

/// What the other side can hold.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Target {
    pub places: Scale,
    /// The most digits before the point.
    pub whole_digits: u16,
    pub holds_negative: bool,
}

/// Each way the amount would be changed. All are reported, not only the first.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Losses {
    /// Decimal places would be cut off.
    pub places: bool,
    /// It has too many digits before the point.
    pub size: bool,
    pub sign: bool,
}

impl Losses {
    /// An error unless nothing is lost. Rounding could mend lost places, but not a lost size or sign.
    pub fn refuse(self) -> Result<(), ConversionError> {
        if self.size || self.sign {
            Err(ConversionError::Unrepresentable)
        } else if self.places {
            Err(ConversionError::Inexact)
        } else {
            Ok(())
        }
    }
}

pub fn losses(
    amount: &Money,
    target: &Target,
    budget: &mut WorkBudget,
) -> Result<Losses, CommonError> {
    let limit = Decimal::from_parts(BigInt::one(), Scale::new(-i32::from(target.whole_digits)));
    let size = Decimal::from_money(&amount.abs())?;
    Ok(Losses {
        places: !fits_places(amount, target.places, budget)?,
        size: compare_decimal(&size, &limit, budget)?.is_ge(),
        sign: amount.is_negative() && !target.holds_negative,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::validation::WorkCost;

    fn found(amount: &str) -> Losses {
        let target = Target {
            places: Scale::new(2),
            whole_digits: 4,
            holds_negative: false,
        };
        let mut budget = WorkBudget::new(WorkCost {
            work: 100_000,
            bytes: 100_000,
        });
        losses(
            &Money::parse(amount).expect("an amount"),
            &target,
            &mut budget,
        )
        .expect("within budget")
    }

    #[test]
    fn places_size_and_sign_are_reported_apart_and_together() {
        let lost = |places, size, sign| Losses { places, size, sign };
        for fits in ["0", "9999.99", "1.5000"] {
            assert_eq!(found(fits).refuse(), Ok(()), "{fits}");
        }
        assert_eq!(found("1.005"), lost(true, false, false));
        assert_eq!(found("10000"), lost(false, true, false));
        assert_eq!(found("-1"), lost(false, false, true));
        assert_eq!(found("-10000.001"), lost(true, true, true));
    }

    #[test]
    fn only_lost_places_can_be_mended_by_rounding() {
        assert_eq!(found("1.005").refuse(), Err(ConversionError::Inexact));
        assert_eq!(
            found("10000").refuse(),
            Err(ConversionError::Unrepresentable)
        );
        assert_eq!(found("-1").refuse(), Err(ConversionError::Unrepresentable));
    }
}
