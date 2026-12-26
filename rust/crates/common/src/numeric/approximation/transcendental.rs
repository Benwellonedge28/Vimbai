//! Exponentials, logarithms, powers and roots.
//!
//! Everything is worked out in whole numbers of a very small unit, twice: once always rounding down and once always rounding up. The true
//! answer is therefore between the two whatever was rounded on the way. If they end up too far apart, it is done again with a smaller
//! unit.

use bigdecimal::num_bigint::{BigInt, Sign};
use bigdecimal::num_traits::{One, Signed, Zero};

use super::{Enclosure, Method};
use crate::errors::{ArithmeticError, CommonError};
use crate::numeric::decimal::{compare_decimal, Decimal};
use crate::numeric::fractions::Rational;
use crate::numeric::integer::{
    charge_product, checked_add, checked_divide, checked_multiply, checked_subtract, power_of_ten,
    words,
};
use crate::numeric::precision::Scale;
use crate::validation::WorkBudget;

/// *e* to the power `x`. The two ends are at most one unit apart in the last of `places` decimal places.
pub fn exponential(
    x: &Decimal,
    places: u16,
    budget: &mut WorkBudget,
) -> Result<Enclosure, CommonError> {
    let x = Rational::from_decimal(x, budget)?;
    if x.numerator().is_zero() {
        return Ok(Enclosure::exact(Decimal::from_integer(1)));
    }
    refined(
        places,
        Method::ExponentialSeries1,
        budget,
        |unit, budget| {
            let x = unit.of(&x, budget)?;
            unit.exponential(&x, budget)
        },
    )
}

/// The logarithm of `x` to the base *e*. Zero and anything below it have none.
pub fn natural_logarithm(
    x: &Decimal,
    places: u16,
    budget: &mut WorkBudget,
) -> Result<Enclosure, CommonError> {
    let x = above_zero(x, budget)?;
    if x == Rational::from_integer(BigInt::one()) {
        return Ok(Enclosure::exact(Decimal::from_integer(0)));
    }
    refined(places, Method::LogarithmSeries1, budget, |unit, budget| {
        unit.logarithm(&x, budget)
    })
}

/// `base` to a power that may be a fraction, as interest for 91 days of 365 needs. The base has to be above zero.
pub fn power(
    base: &Decimal,
    exponent: &Rational,
    places: u16,
    budget: &mut WorkBudget,
) -> Result<Enclosure, CommonError> {
    let one = BigInt::one();
    let positive = above_zero(base, budget)?;
    if exponent.numerator().is_zero() || positive == Rational::from_integer(one.clone()) {
        return Ok(Enclosure::exact(Decimal::from_integer(1)));
    }
    if *exponent == Rational::from_integer(one) {
        return Ok(Enclosure::exact(base.clone()));
    }
    refined(
        places,
        Method::ExponentialSeries1,
        budget,
        |unit, budget| {
            let logarithm = unit.logarithm(&positive, budget)?;
            let product = unit.scaled(&logarithm, exponent, budget)?;
            unit.exponential(&product, budget)
        },
    )
}

/// The root of a number that is not below zero.
pub fn square_root(
    x: &Decimal,
    places: u16,
    budget: &mut WorkBudget,
) -> Result<Enclosure, CommonError> {
    if x.sign() == Sign::Minus {
        return Err(ArithmeticError::Undefined.into());
    }
    let square = Rational::from_decimal(x, budget)?;
    let unit = power_of_ten(u64::from(places), budget)?;
    let units = checked_multiply(&unit, &unit, budget)?;
    let units = checked_multiply(square.numerator(), &units, budget)?;
    let (units, rest) = checked_divide(&units, square.denominator(), budget)?;
    // the library closes in on the root in a few divisions of this size
    for _ in 0..8 {
        charge_product(budget, words(&units), words(&units))?;
    }
    let root = units.sqrt();
    let exact = rest.is_zero() && checked_multiply(&root, &root, budget)? == units;
    let scale = Scale::new(i32::from(places));
    let lower = Decimal::from_parts(root.clone(), scale);
    if exact {
        return Ok(Enclosure::exact(lower));
    }
    let upper = Decimal::from_parts(root + 1, scale);
    Enclosure::new(lower, upper, Method::IntegerRoot1, budget)
}

fn above_zero(x: &Decimal, budget: &mut WorkBudget) -> Result<Rational, CommonError> {
    if x.sign() != Sign::Plus {
        return Err(ArithmeticError::Undefined.into());
    }
    Rational::from_decimal(x, budget)
}

/// Two whole numbers of units with the true value between them.
#[derive(Clone, Debug)]
struct Span {
    low: BigInt,
    high: BigInt,
}

impl Span {
    fn negated(self) -> Self {
        Span {
            low: -self.high,
            high: -self.low,
        }
    }
}

/// Work with ever smaller units until the answer is narrow enough. The caller's budget is what ends it when it never is.
fn refined(
    places: u16,
    method: Method,
    budget: &mut WorkBudget,
    mut attempt: impl FnMut(&Unit, &mut WorkBudget) -> Result<Span, CommonError>,
) -> Result<Enclosure, CommonError> {
    // one place more than asked, so that rounding the ends outward does not use up the whole width
    let shown = u32::from(places) + 1;
    let widest = Decimal::from_parts(BigInt::one(), Scale::new(i32::from(places)));
    let mut finer = 10_u32;
    loop {
        let unit = Unit::new(shown + finer, budget)?;
        let span = attempt(&unit, budget)?;
        let cut = power_of_ten(u64::from(finer), budget)?;
        let scale = Scale::new(i32::from(places) + 1);
        let low = Decimal::from_parts(divide_down(&span.low, &cut, budget)?, scale);
        let high = Decimal::from_parts(divide_up(&span.high, &cut, budget)?, scale);
        let answer = Enclosure::new(low, high, method, budget)?;
        let width = answer.width(budget)?;
        if compare_decimal(&width, &widest, budget)?.is_le() {
            return Ok(answer);
        }
        finer = finer.checked_mul(2).ok_or(ArithmeticError::Overflow)?;
    }
}

/// How many units make one.
struct Unit(BigInt);

impl Unit {
    fn new(places: u32, budget: &mut WorkBudget) -> Result<Self, CommonError> {
        power_of_ten(places.into(), budget).map(Unit)
    }

    fn of(&self, value: &Rational, budget: &mut WorkBudget) -> Result<Span, CommonError> {
        let units = checked_multiply(value.numerator(), &self.0, budget)?;
        Ok(Span {
            low: divide_down(&units, value.denominator(), budget)?,
            high: divide_up(&units, value.denominator(), budget)?,
        })
    }

    /// For two spans that are not below zero.
    fn product(&self, a: &Span, b: &Span, budget: &mut WorkBudget) -> Result<Span, CommonError> {
        let low = checked_multiply(&a.low, &b.low, budget)?;
        let high = checked_multiply(&a.high, &b.high, budget)?;
        Ok(Span {
            low: divide_down(&low, &self.0, budget)?,
            high: divide_up(&high, &self.0, budget)?,
        })
    }

    fn scaled(
        &self,
        span: &Span,
        by: &Rational,
        budget: &mut WorkBudget,
    ) -> Result<Span, CommonError> {
        let one = checked_multiply(&span.low, by.numerator(), budget)?;
        let other = checked_multiply(&span.high, by.numerator(), budget)?;
        let (low, high) = if one <= other {
            (one, other)
        } else {
            (other, one)
        };
        Ok(Span {
            low: divide_down(&low, by.denominator(), budget)?,
            high: divide_up(&high, by.denominator(), budget)?,
        })
    }

    /// The function only rises, so its lowest value is at the low end and its highest at the high end.
    fn exponential(&self, x: &Span, budget: &mut WorkBudget) -> Result<Span, CommonError> {
        let low = self.exponential_of(&x.low, budget)?.low;
        let high = self.exponential_of(&x.high, budget)?.high;
        Ok(Span { low, high })
    }

    fn exponential_of(&self, x: &BigInt, budget: &mut WorkBudget) -> Result<Span, CommonError> {
        if x.is_negative() {
            let size = x.abs();
            // e^-x is less than 2^-x, and by then less than one unit
            let whole = checked_divide(&size, &self.0, budget)?.0;
            if whole > BigInt::from(self.0.bits()) {
                return Ok(Span {
                    low: BigInt::zero(),
                    high: BigInt::one(),
                });
            }
            let opposite = self.exponential_of(&size, budget)?;
            let square = checked_multiply(&self.0, &self.0, budget)?;
            return Ok(Span {
                low: divide_down(&square, &opposite.high, budget)?,
                high: divide_up(&square, &opposite.low, budget)?,
            });
        }
        // halve until the part left is at most a half, sum the series there, and square as often as it was halved
        let halvings = (x.bits() + 1).saturating_sub(self.0.bits()) + 1;
        let size = words(x) + halvings / 64;
        charge_product(budget, size, 1)?;
        let part = Span {
            low: x >> halvings,
            high: (x >> halvings) + 1,
        };
        let whole = Span {
            low: self.0.clone(),
            high: self.0.clone(),
        };
        let (mut sum, mut term) = (whole.clone(), whole);
        let mut number = 0_u64;
        // each term is at most half of the one before, so everything after the last is no more than the last
        while term.high > BigInt::one() {
            number += 1;
            let next = self.product(&term, &part, budget)?;
            term = Span {
                low: divide_down(&next.low, &number.into(), budget)?,
                high: divide_up(&next.high, &number.into(), budget)?,
            };
            sum.low = checked_add(&sum.low, &term.low, budget)?;
            sum.high = checked_add(&sum.high, &term.high, budget)?;
        }
        sum.high = checked_add(&sum.high, &term.high, budget)?;
        for _ in 0..halvings {
            sum = self.product(&sum, &sum, budget)?;
        }
        Ok(sum)
    }

    /// `x = m * 2^n` with `m` between a half and two. Then `ln x = n ln 2 + ln m`.
    fn logarithm(&self, x: &Rational, budget: &mut WorkBudget) -> Result<Span, CommonError> {
        let (over, under) = (x.numerator(), x.denominator());
        let bits = |value: &BigInt| i64::try_from(value.bits());
        let twos = match (bits(over), bits(under)) {
            (Ok(over), Ok(under)) => over - under,
            _ => return Err(ArithmeticError::Overflow.into()),
        };
        let shift = twos.unsigned_abs();
        charge_product(budget, words(over).max(words(under)) + shift / 64, 1)?;
        let (over, under) = if twos >= 0 {
            (over.clone(), under << shift)
        } else {
            (over << shift, under.clone())
        };
        let rest = self.logarithm_between(&over, &under, budget)?;
        let two = self.logarithm_between(&2.into(), &1.into(), budget)?;
        let twos = Rational::from_integer(twos.into());
        let twos = self.scaled(&two, &twos, budget)?;
        Ok(Span {
            low: checked_add(&twos.low, &rest.low, budget)?,
            high: checked_add(&twos.high, &rest.high, budget)?,
        })
    }

    /// `ln (over / under)` for a fraction from a half to two. With `t = (over - under) / (over + under)` it is
    /// `2 (t + t^3/3 + t^5/5 + ...)`, and `t` is at most a third.
    fn logarithm_between(
        &self,
        over: &BigInt,
        under: &BigInt,
        budget: &mut WorkBudget,
    ) -> Result<Span, CommonError> {
        if over < under {
            return Ok(self.logarithm_between(under, over, budget)?.negated());
        }
        let difference = checked_subtract(over, under, budget)?;
        let sum = checked_add(over, under, budget)?;
        let units = checked_multiply(&difference, &self.0, budget)?;
        let first = Span {
            low: divide_down(&units, &sum, budget)?,
            high: divide_up(&units, &sum, budget)?,
        };
        let square = self.product(&first, &first, budget)?;
        let mut total = first.clone();
        let mut raised = first;
        let mut number = 1_u64;
        // each term is at most a ninth of the one before, so everything after the last is less than the last
        while raised.high > BigInt::one() {
            number += 2;
            raised = self.product(&raised, &square, budget)?;
            let low = divide_down(&raised.low, &number.into(), budget)?;
            let high = divide_up(&raised.high, &number.into(), budget)?;
            total.low = checked_add(&total.low, &low, budget)?;
            total.high = checked_add(&total.high, &high, budget)?;
        }
        total.high = checked_add(&total.high, &raised.high, budget)?;
        Ok(Span {
            low: total.low * 2,
            high: total.high * 2,
        })
    }
}

/// `a / b` to a whole number, down. `b` is above zero.
fn divide_down(a: &BigInt, b: &BigInt, budget: &mut WorkBudget) -> Result<BigInt, CommonError> {
    let (quotient, rest) = checked_divide(a, b, budget)?;
    Ok(if rest.is_negative() {
        quotient - 1
    } else {
        quotient
    })
}

fn divide_up(a: &BigInt, b: &BigInt, budget: &mut WorkBudget) -> Result<BigInt, CommonError> {
    let (quotient, rest) = checked_divide(a, b, budget)?;
    Ok(if rest.is_positive() {
        quotient + 1
    } else {
        quotient
    })
}

#[cfg(test)]
mod tests {
    use super::super::error_bounds::tests::{budget, d};
    use super::*;
    use crate::errors::ResourceError;
    use crate::validation::WorkCost;

    /// `published` has to have more places than were asked for, so that cutting it off does not matter.
    fn encloses(answer: Result<Enclosure, CommonError>, published: &str, places: u16) {
        let answer = answer.expect("an answer");
        let one = Decimal::from_parts(1.into(), Scale::new(i32::from(places)));
        let width = answer.width(&mut budget()).expect("a width");
        let narrow = compare_decimal(&width, &one, &mut budget()).expect("compared");
        assert!(narrow.is_le(), "{answer:?}");
        let inside = answer.contains(&d(published), &mut budget());
        assert_eq!(inside, Ok(true), "{answer:?} without {published}");
    }

    // The expected digits were worked out by another program, Python's decimal module.
    #[test]
    fn published_values_are_inside() {
        for (x, published) in [
            (
                "1",
                "2.71828182845904523536028747135266249775724709369995957496696762772",
            ),
            (
                "-3.7",
                "0.02472352647033939120275738298340262934450507033787063596327742",
            ),
            (
                "100",
                "26881171418161354484126255515800135873611118.77374192241519160861528028703490956491415887109721984571081167087",
            ),
        ] {
            encloses(exponential(&d(x), 50, &mut budget()), published, 50);
        }
        for (x, published) in [
            ("2", "0.69314718055994530941723212145817656807550013436025525412068000949"),
            ("10", "2.30258509299404568401799145468436420760110148862877297603332790096"),
            ("0.1", "-2.30258509299404568401799145468436420760110148862877297603332790096"),
            ("1.000000000000000000000000000001", "0.00000000000000000000000000000099999999999999999999999999999950000000000000000000000000000003333"),
        ] {
            encloses(natural_logarithm(&d(x), 50, &mut budget()), published, 50);
        }
        let root = square_root(&d("2"), 50, &mut budget());
        encloses(
            root,
            "1.41421356237309504880168872420969807856967187537694807317667973799",
            50,
        );
    }

    #[test]
    fn interest_for_part_of_a_year_keeps_every_digit_asked_for() {
        let part =
            |days: i32| Rational::new(days.into(), 365.into(), &mut budget()).expect("a part");
        let grown = power(&d("1.05"), &part(91), 40, &mut budget());
        encloses(
            grown,
            "1.01223840696104372560328012054102134234371360674347163535807717389",
            40,
        );
        let shrunk = power(&d("0.5"), &part(3832), 40, &mut budget());
        assert!(shrunk.is_ok());
        assert_eq!(
            power(
                &d("0.5"),
                &Rational::from_integer(1.into()),
                40,
                &mut budget()
            ),
            Ok(Enclosure::exact(d("0.5")))
        );
    }

    #[test]
    fn the_answers_that_are_exact_are_said_to_be() {
        let exact = |answer: Result<Enclosure, CommonError>, value: &str| {
            assert_eq!(answer, Ok(Enclosure::exact(d(value))));
        };
        exact(exponential(&d("0.00"), 9, &mut budget()), "1");
        exact(natural_logarithm(&d("1.0"), 9, &mut budget()), "0");
        exact(square_root(&d("0"), 9, &mut budget()), "0");
        exact(square_root(&d("6.25"), 9, &mut budget()), "2.5");
        exact(
            power(&d("7"), &Rational::from_integer(0.into()), 9, &mut budget()),
            "1",
        );
        let not_quite = square_root(&d("6.2500000000000000000000001"), 9, &mut budget());
        assert_eq!(
            not_quite.map(|root| root.method()),
            Ok(Method::IntegerRoot1)
        );
    }

    #[test]
    fn where_there_is_no_answer_none_is_given() {
        let undefined = Err(ArithmeticError::Undefined.into());
        for x in ["0", "-1"] {
            assert_eq!(natural_logarithm(&d(x), 9, &mut budget()), undefined);
            let half = Rational::new(1.into(), 2.into(), &mut budget()).expect("a half");
            assert_eq!(power(&d(x), &half, 9, &mut budget()), undefined);
        }
        assert_eq!(square_root(&d("-1"), 9, &mut budget()), undefined);
    }

    #[test]
    fn a_logarithm_undoes_an_exponential() {
        for x in ["0.001", "0.5", "1.75", "-2.25", "12.5", "-20"] {
            let up = exponential(&d(x), 40, &mut budget()).expect("an answer");
            let low = natural_logarithm(up.lower(), 20, &mut budget()).expect("an answer");
            let high = natural_logarithm(up.upper(), 20, &mut budget()).expect("an answer");
            let both = Enclosure::new(
                low.lower().clone(),
                high.upper().clone(),
                Method::LogarithmSeries1,
                &mut budget(),
            );
            encloses(both, x, 19);
        }
    }

    #[test]
    fn a_very_small_answer_is_near_zero_and_a_very_large_one_runs_out_of_budget() {
        let small = exponential(&d("-1000000000"), 20, &mut budget());
        encloses(small, "0", 20);
        let spent = |answer| {
            assert!(
                matches!(
                    answer,
                    Err(CommonError::Resource(
                        ResourceError::WorkExceeded | ResourceError::MemoryExceeded
                    ))
                ),
                "{answer:?}"
            );
        };
        spent(exponential(&d("1000000000"), 20, &mut budget()));
        let mut little = WorkBudget::new(WorkCost {
            work: 100,
            bytes: 10_000,
        });
        spent(natural_logarithm(&d("2"), 50, &mut little));
    }
}
