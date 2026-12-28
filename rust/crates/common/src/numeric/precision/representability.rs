//! Whether a fraction can be written as a decimal without rounding.

use bigdecimal::num_bigint::BigInt;
use bigdecimal::num_traits::{One, Zero};

use super::Scale;
use crate::errors::CommonError;
use crate::numeric::fractions::Rational;
use crate::numeric::integer::{charge_product, checked_divide, words};
use crate::validation::WorkBudget;

/// The fewest decimal places that hold a fraction exactly.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Coarsest {
    /// Zero is exact at every scale.
    Any,
    At(Scale),
    /// The digits never end, as with one third.
    Never,
}

/// Find the fewest places that hold the value. A fraction in lowest terms ends only if nothing but twos and fives divide its
/// denominator.
pub fn coarsest_scale(value: &Rational, budget: &mut WorkBudget) -> Result<Coarsest, CommonError> {
    if value.numerator().is_zero() {
        return Ok(Coarsest::Any);
    }
    let (rest, twos) = strip(value.denominator(), 2, budget)?;
    let (rest, fives) = strip(&rest, 5, budget)?;
    if !rest.is_one() {
        return Ok(Coarsest::Never);
    }
    let places = if twos == 0 && fives == 0 {
        // a whole number: every ten it divides by is a place less
        let (_, tens) = strip(value.numerator(), 10, budget)?;
        -tens
    } else {
        twos.max(fives)
    };
    Ok(Coarsest::At(Scale::try_from_i64(places)?))
}

/// Whether the value can be written with this many places and nothing lost.
pub fn is_representable(
    value: &Rational,
    scale: Scale,
    budget: &mut WorkBudget,
) -> Result<bool, CommonError> {
    Ok(match coarsest_scale(value, budget)? {
        Coarsest::Any => true,
        Coarsest::At(coarsest) => coarsest <= scale,
        Coarsest::Never => false,
    })
}

/// Divide by `factor` as often as it goes: what is left, and how often it went.
fn strip(
    value: &BigInt,
    factor: u32,
    budget: &mut WorkBudget,
) -> Result<(BigInt, i64), CommonError> {
    if factor == 2 {
        // binary numbers show their twos without dividing
        charge_product(budget, words(value), 1)?;
        let twos = value.trailing_zeros().unwrap_or(0);
        return Ok((value >> twos, i64::try_from(twos).unwrap_or(i64::MAX)));
    }
    let factor = BigInt::from(factor);
    let mut left = value.clone();
    let mut times = 0;
    loop {
        let (quotient, remainder) = checked_divide(&left, &factor, budget)?;
        if !remainder.is_zero() {
            return Ok((left, times));
        }
        left = quotient;
        times += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::errors::ResourceError;
    use crate::validation::WorkCost;

    fn plenty() -> WorkBudget {
        WorkBudget::new(WorkCost {
            work: 1_000_000,
            bytes: 1_000_000,
        })
    }

    fn fraction(numerator: i64, denominator: i64) -> Rational {
        Rational::new(
            BigInt::from(numerator),
            BigInt::from(denominator),
            &mut plenty(),
        )
        .expect("a fraction")
    }

    #[test]
    fn an_eighth_ends_and_a_third_does_not() {
        for (numerator, denominator, places) in [
            (1, 8, 3),
            (1, 5, 1),
            (1, 40, 3),
            (-7, 2, 1),
            (7, 1, 0),
            (1_200, 1, -2),
            (6, 3, 0),
        ] {
            assert_eq!(
                coarsest_scale(&fraction(numerator, denominator), &mut plenty()),
                Ok(Coarsest::At(Scale::new(places))),
                "{numerator}/{denominator}"
            );
        }
        for denominator in [3, 6, 7, 30] {
            assert_eq!(
                coarsest_scale(&fraction(1, denominator), &mut plenty()),
                Ok(Coarsest::Never)
            );
        }
        assert_eq!(
            coarsest_scale(&fraction(0, 9), &mut plenty()),
            Ok(Coarsest::Any)
        );
    }

    #[test]
    fn a_value_may_fit_one_scale_and_not_another() {
        let value = fraction(1, 8);
        let fits = |places| is_representable(&value, Scale::new(places), &mut plenty());
        assert_eq!((fits(2), fits(3), fits(9)), (Ok(false), Ok(true), Ok(true)));
        assert_eq!(
            is_representable(&fraction(1, 3), Scale::new(9), &mut plenty()),
            Ok(false)
        );
    }

    #[test]
    fn running_out_is_not_an_answer() {
        let mut nothing = WorkBudget::new(WorkCost::default());
        assert_eq!(
            is_representable(&fraction(1, 8), Scale::new(3), &mut nothing),
            Err(ResourceError::WorkExceeded.into())
        );
    }
}
