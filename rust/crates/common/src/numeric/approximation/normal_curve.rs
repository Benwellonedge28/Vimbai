//! The bell curve: how likely a chance result is to stay below a value, and how high the curve is there.

use bigdecimal::num_bigint::{BigInt, Sign};

use super::{exponential, Enclosure, Method};
use crate::errors::{CommonError, ValidationError};
use crate::numeric::decimal::{compare_decimal, multiply_decimal, parse_decimal, Decimal};
use crate::numeric::fractions::Rational;
use crate::numeric::integer::{checked_divide, checked_multiply, power_of_ten};
use crate::numeric::precision::{PrecisionContext, Scale};
use crate::numeric::rounding::RoundingMode;
use crate::validation::WorkBudget;

/// 1 over the root of two pi, cut off after a hundred places.
const HEIGHT: &str = "0.3989422804014326779399460599343818684758586311649346576659258296706579258993018385012523339073069364";

/// More places than this need more digits of [`HEIGHT`].
const MOST_PLACES: u16 = 60;

/// The part of the curve below `x`, from 0 to 1. The two ends are at most one unit apart in the last of `places` places.
pub fn normal_below(
    x: &Decimal,
    places: u16,
    budget: &mut WorkBudget,
) -> Result<Enclosure, CommonError> {
    if places > MOST_PLACES {
        return Err(ValidationError::OutOfRange.into());
    }
    let one = Enclosure::exact(Decimal::from_integer(1));
    if x.sign() == Sign::Minus {
        return one.minus(&normal_below(&x.negated(), places, budget)?, budget);
    }
    let half = Decimal::from_parts(5.into(), Scale::new(1));
    if x.is_zero() {
        return Ok(Enclosure::exact(half));
    }
    // what is left above x is less than e^(-x^2 / 2), and from here on that is less than the last place
    let square = multiply_decimal(x, x, budget)?;
    let far = Decimal::from_integer(5 * i64::from(places.max(1)));
    if compare_decimal(&square, &far, budget)?.is_ge() {
        let below = one.minus(&Enclosure::exact(unit(places)), budget)?;
        let (below, one) = (below.lower().clone(), one.upper().clone());
        return Enclosure::new(below, one, Method::NormalSeries1, budget);
    }
    // the curve at x, times x + x^3/3 + x^5/(3*5) + x^7/(3*5*7) + ...
    let context = PrecisionContext {
        digits: (u32::from(places) + 12)
            .try_into()
            .unwrap_or(std::num::NonZeroU32::MIN),
        rounding: RoundingMode::HalfEven,
    };
    // counted in whole units of the last place but twelve, the lower end cut off and the upper one raised
    let (x_units, square) = (
        Rational::from_decimal(x, budget)?,
        Rational::from_decimal(&square, budget)?,
    );
    let finest = places + 12;
    let one = power_of_ten(u64::from(finest), budget)?;
    let enough = power_of_ten(7, budget)?;
    let first = checked_multiply(x_units.numerator(), &one, budget)?;
    let mut low = checked_divide(&first, x_units.denominator(), budget)?.0;
    let mut high: BigInt = &low + 1;
    let (mut sum_low, mut sum_high) = (low.clone(), high.clone());
    let mut number = 1_i64;
    loop {
        number += 2;
        let by = checked_multiply(square.denominator(), &number.into(), budget)?;
        let raised = checked_multiply(&low, square.numerator(), budget)?;
        low = checked_divide(&raised, &by, budget)?.0;
        let raised = checked_multiply(&high, square.numerator(), budget)?;
        high = checked_divide(&raised, &by, budget)?.0 + 1;
        sum_low += &low;
        sum_high += &high;
        // once each term is at most half of the one before, everything after the last is no more than the last
        let halving = checked_multiply(square.denominator(), &(number / 2).into(), budget)?;
        if *square.numerator() <= halving && high <= enough {
            break;
        }
    }
    let scale = Scale::new(i32::from(finest));
    let sum = Enclosure::new(
        Decimal::from_parts(sum_low, scale),
        Decimal::from_parts(sum_high + high, scale),
        Method::NormalSeries1,
        budget,
    )?;
    // the sum can be as large as the curve is low, so the curve needs that many places more
    let above_half = normal_height(x, 3 * places + 12, budget)?.times(&sum, budget)?;
    let answer = part(&above_half, 1, &context, budget)?.plus(&Enclosure::exact(half), budget)?;
    let (lower, upper) = (answer.lower().clone(), answer.upper().clone());
    Enclosure::new(lower, upper, Method::NormalSeries1, budget)
}

/// How high the curve is at `x`. `places` is as for [`normal_below`], but may go to 200; the height is known to a hundred
/// digits of its own.
pub fn normal_height(
    x: &Decimal,
    places: u16,
    budget: &mut WorkBudget,
) -> Result<Enclosure, CommonError> {
    if places > 200 {
        return Err(ValidationError::OutOfRange.into());
    }
    let cut_off = parse_decimal(HEIGHT, budget)?;
    let one_more = Enclosure::exact(cut_off.clone()).plus(&Enclosure::exact(unit(100)), budget)?;
    let middle = Enclosure::new(
        cut_off,
        one_more.upper().clone(),
        Method::NormalSeries1,
        budget,
    )?;
    let square = multiply_decimal(x, x, budget)?;
    let half = Decimal::from_parts((-5).into(), Scale::new(1));
    let fallen = exponential(&multiply_decimal(&square, &half, budget)?, places, budget)?;
    middle.times(&fallen, budget)
}

/// One in the last of so many places.
fn unit(places: u16) -> Decimal {
    Decimal::from_parts(1.into(), Scale::new(i32::from(places)))
}

/// Divided by a whole number and cut to the digits in use, outward.
fn part(
    value: &Enclosure,
    by: i64,
    context: &PrecisionContext,
    budget: &mut WorkBudget,
) -> Result<Enclosure, CommonError> {
    let by = Rational::from_integer(by.into());
    let mut end = |end: &Decimal| {
        let end = Rational::from_decimal(end, budget)?.over(&by, budget)?;
        Enclosure::of_fraction(&end, context, budget)
    };
    let (lower, upper) = (end(value.lower())?, end(value.upper())?);
    Enclosure::new(
        lower.lower().clone(),
        upper.upper().clone(),
        Method::NormalSeries1,
        budget,
    )
}

#[cfg(test)]
mod tests {
    use super::super::error_bounds::tests::{budget, d};
    use super::*;

    fn holds(answer: Result<Enclosure, CommonError>, published: &str, places: u16) {
        let answer = answer.expect("an answer");
        assert_eq!(
            answer.contains(&d(published), &mut budget()),
            Ok(true),
            "{answer:?} without {published}"
        );
        let width = answer.width(&mut budget()).expect("a width");
        assert!(width <= unit(places), "{answer:?}");
    }

    // The expected digits were worked out by another program, with Python's decimal module.
    #[test]
    fn the_part_below_a_value_is_known_to_every_place_asked_for() {
        for (x, below) in [
            (
                "0.35",
                "0.63683065117561907122325995242773551762355722710217039935681998760510751128",
            ),
            (
                "1",
                "0.84134474606854294858523254563203792247791296672660439098739445024299144198",
            ),
            (
                "-2.5",
                "0.00620966532577613516697810457419222112789774692309276826856285470333023640",
            ),
            (
                "6",
                "0.99999999901341235496230185929913586760195798133020875002097127752298478382",
            ),
        ] {
            for places in [4, 20, 50] {
                holds(normal_below(&d(x), places, &mut budget()), below, places);
            }
        }
        let half = normal_below(&d("0"), 20, &mut budget());
        assert_eq!(half, Ok(Enclosure::exact(d("0.5"))));
    }

    #[test]
    fn far_out_there_is_nothing_left_above_and_nothing_below() {
        let above = normal_below(&d("40"), 20, &mut budget()).expect("an answer");
        assert_eq!(above.upper(), &d("1"));
        let below = normal_below(&d("-40"), 20, &mut budget()).expect("an answer");
        assert_eq!(below.lower(), &d("0"));
        assert!(normal_below(&d("1"), 61, &mut budget()).is_err());
    }

    #[test]
    fn the_curve_is_as_high_as_published() {
        holds(
            normal_height(&d("0.35"), 60, &mut budget()),
            "0.3752403469169378783741698774558425775958038151176445606095900022018790632392746848061965536258188366846538557563190",
            59,
        );
    }
}
