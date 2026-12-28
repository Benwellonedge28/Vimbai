//! Finding where a function is zero.

use std::num::NonZeroU32;

use bigdecimal::num_bigint::Sign;

use super::{Enclosure, Method, Tolerance};
use crate::errors::{ArithmeticError, CommonError, ValidationError};
use crate::numeric::decimal::{add_decimal, Decimal};
use crate::numeric::fractions::Rational;
use crate::numeric::precision::{PrecisionContext, Scale};
use crate::numeric::rounding::{quantize, round_to_digits, QuantizationPolicy, RoundingMode};
use crate::validation::{WorkBudget, WorkCost};

/// Where the function changes its sign, and in how many steps that was found.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Root {
    pub place: Enclosure,
    pub steps: u32,
}

/// Find a zero of `function` between `lower` and `upper` by halving, until the tolerance is met.
///
/// The function has to have opposite signs at the two ends, and must not jump in between. There may be more zeros than the one found.
/// The function gives an [`Enclosure`], so it may be approximate itself; if it cannot tell its own sign somewhere, the search stops with
/// an error and it has to be worked out more finely.
pub fn solve_root(
    mut function: impl FnMut(&Decimal, &mut WorkBudget) -> Result<Enclosure, CommonError>,
    lower: &Decimal,
    upper: &Decimal,
    tolerance: &Tolerance,
    budget: &mut WorkBudget,
) -> Result<Root, CommonError> {
    let mut place = Enclosure::new(lower.clone(), upper.clone(), Method::Bisection1, budget)?;
    let mut sign = |at: &Decimal, budget: &mut WorkBudget| {
        budget.charge(WorkCost::work(1))?;
        let sign = function(at, budget)?.sign();
        sign.ok_or(CommonError::from(ArithmeticError::NotConverged))
    };
    let at_lower = sign(lower, budget)?;
    let at_upper = sign(upper, budget)?;
    for (end, sign) in [(lower, at_lower), (upper, at_upper)] {
        if sign == Sign::NoSign {
            let place = Enclosure::exact(end.clone());
            return Ok(Root { place, steps: 0 });
        }
    }
    if at_lower == at_upper {
        return Err(ValidationError::Failed.into());
    }
    let mut steps = 0;
    while !tolerance.accepts(&place, budget)? {
        let middle = near_middle(&place, budget)?;
        let (lower, upper) = match sign(&middle, budget)? {
            Sign::NoSign => {
                place = Enclosure::exact(middle);
                steps += 1;
                break;
            }
            sign if sign == at_lower => (middle, place.upper().clone()),
            _ => (place.lower().clone(), middle),
        };
        place = Enclosure::new(lower, upper, Method::Bisection1, budget)?;
        steps += 1;
    }
    Ok(Root { place, steps })
}

/// A short decimal within a tenth of the width of the true middle, so that the numbers do not grow longer at every step.
pub(in crate::numeric) fn near_middle(
    place: &Enclosure,
    budget: &mut WorkBudget,
) -> Result<Decimal, CommonError> {
    let width = Rational::from_decimal(&place.width(budget)?, budget)?;
    let one_digit = PrecisionContext {
        digits: NonZeroU32::MIN,
        rounding: RoundingMode::TowardZero,
    };
    let width = round_to_digits(&width, &one_digit, budget)?.into_value();
    let places = width.scale().plus(Scale::new(1))?;
    let both = add_decimal(place.lower(), place.upper(), budget)?;
    let two = Rational::from_integer(2.into());
    let middle = Rational::from_decimal(&both, budget)?.over(&two, budget)?;
    let policy = QuantizationPolicy::to_places(places, RoundingMode::TowardZero);
    Ok(quantize(&middle, &policy, budget)?.into_value())
}

#[cfg(test)]
mod tests {
    use super::super::error_bounds::tests::{between, budget, d};
    use super::*;
    use crate::errors::ResourceError;
    use crate::numeric::decimal::{multiply_decimal, subtract_decimal};

    fn less_than_square(
        by: &'static str,
    ) -> impl FnMut(&Decimal, &mut WorkBudget) -> Result<Enclosure, CommonError> {
        move |x, budget| {
            let square = multiply_decimal(x, x, budget)?;
            Ok(Enclosure::exact(subtract_decimal(&square, &d(by), budget)?))
        }
    }

    fn within(absolute: &str) -> Tolerance {
        Tolerance::new(d(absolute), d("0")).expect("not negative")
    }

    #[test]
    fn the_square_root_of_two_is_closed_in_on_to_forty_places() {
        let tolerance = within(&format!("0.{}1", "0".repeat(39)));
        let root = solve_root(
            less_than_square("2"),
            &d("1"),
            &d("2"),
            &tolerance,
            &mut budget(),
        );
        let root = root.expect("found");
        assert_eq!(root.place.method(), Method::Bisection1);
        assert!(tolerance
            .accepts(&root.place, &mut budget())
            .expect("checked"));
        // published digits, the last one cut and then raised
        for (digits, inside) in [
            ("1.41421356237309504880168872420969807856967187537694", true),
            ("1.41421356237309504880168872420969807857", false),
        ] {
            let found = root.place.contains(&d(digits), &mut budget());
            assert_eq!(found, Ok(inside), "{:?}", root.place);
        }
        assert!(
            root.place.upper().scale().get() <= 43,
            "digits kept growing"
        );
    }

    #[test]
    fn a_zero_that_is_hit_is_exact() {
        for (lower, upper) in [("1", "3"), ("2", "3"), ("1", "2")] {
            let root = solve_root(
                less_than_square("4"),
                &d(lower),
                &d(upper),
                &within("0"),
                &mut budget(),
            );
            assert_eq!(root.expect("found").place, Enclosure::exact(d("2")));
        }
    }

    #[test]
    fn without_a_change_of_sign_a_clear_sign_or_a_budget_there_is_no_answer() {
        let solve = |by, from, budget: &mut WorkBudget| {
            solve_root(
                less_than_square(by),
                &d(from),
                &d("2"),
                &within("0.001"),
                budget,
            )
        };
        assert_eq!(
            solve("-1", "-1", &mut budget()),
            Err(ValidationError::Failed.into())
        );
        assert_eq!(
            solve(
                "2",
                "1",
                &mut WorkBudget::new(WorkCost {
                    work: 60,
                    bytes: 10_000
                })
            ),
            Err(ResourceError::WorkExceeded.into())
        );
        let vague = |_: &Decimal, _: &mut WorkBudget| Ok(between("-1", "1"));
        assert_eq!(
            solve_root(vague, &d("1"), &d("2"), &within("1"), &mut budget()),
            Err(ArithmeticError::NotConverged.into())
        );
    }
}
