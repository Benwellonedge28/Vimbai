//! A value between known points.

use std::cmp::Ordering;

use crate::errors::{CommonError, ValidationError};
use crate::numeric::decimal::{compare_decimal, subtract_decimal, Decimal};
use crate::numeric::fractions::Rational;
use crate::validation::WorkBudget;

/// How to go from one point to the next.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Between {
    StraightLine,
    /// The value of the last point before it, as a rate that holds until the next is set.
    LastKnown,
}

/// What to do before the first point and after the last.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outside {
    Refuse,
    /// The value of the nearest end.
    HoldEnds,
}

/// The value at `x`, given points of `(x, y)`. It is an exact fraction, so there is nothing approximate about it until it is rounded.
///
/// The points have to come in increasing order of `x`, each only once.
pub fn interpolate(
    points: &[(Decimal, Decimal)],
    x: &Decimal,
    between: Between,
    outside: Outside,
    budget: &mut WorkBudget,
) -> Result<Rational, CommonError> {
    let (Some(first), Some(last)) = (points.first(), points.last()) else {
        return Err(ValidationError::Missing.into());
    };
    for pair in points.windows(2) {
        if compare_decimal(&pair[0].0, &pair[1].0, budget)?.is_ge() {
            return Err(ValidationError::Conflict.into());
        }
    }
    for (end, beyond) in [(first, Ordering::Less), (last, Ordering::Greater)] {
        if compare_decimal(x, &end.0, budget)? == beyond {
            return match outside {
                Outside::Refuse => Err(ValidationError::OutOfRange.into()),
                Outside::HoldEnds => Rational::from_decimal(&end.1, budget),
            };
        }
    }
    let mut before = first;
    for point in points {
        match compare_decimal(&point.0, x, budget)? {
            Ordering::Less => before = point,
            Ordering::Equal => return Rational::from_decimal(&point.1, budget),
            Ordering::Greater => {
                let start = Rational::from_decimal(&before.1, budget)?;
                if between == Between::LastKnown {
                    return Ok(start);
                }
                let mut gap = |to: &Decimal, from: &Decimal| {
                    let gap = subtract_decimal(to, from, budget)?;
                    Rational::from_decimal(&gap, budget)
                };
                let (rise, run) = (gap(&point.1, &before.1)?, gap(&point.0, &before.0)?);
                let along = gap(x, &before.0)?;
                let share = along.over(&run, budget)?;
                return start.plus(&rise.times(&share, budget)?, budget);
            }
        }
    }
    // x is not beyond the last point, so one of the points above was at it or after it
    Err(ValidationError::OutOfRange.into())
}

#[cfg(test)]
mod tests {
    use super::super::error_bounds::tests::{budget, d};
    use super::*;

    fn at(
        points: &[(&str, &str)],
        x: &str,
        between: Between,
        outside: Outside,
    ) -> Result<Rational, CommonError> {
        let points: Vec<_> = points.iter().map(|(x, y)| (d(x), d(y))).collect();
        interpolate(&points, &d(x), between, outside, &mut budget())
    }

    fn fraction(over: i32, under: i32) -> Result<Rational, CommonError> {
        Rational::new(over.into(), under.into(), &mut budget())
    }

    #[test]
    fn a_straight_line_is_exact_even_where_the_digits_never_end() {
        let line = |x| {
            at(
                &[("0", "0"), ("1", "1"), ("4", "2")],
                x,
                Between::StraightLine,
                Outside::Refuse,
            )
        };
        assert_eq!(line("0.5"), fraction(1, 2));
        assert_eq!(line("2"), fraction(4, 3));
        for (x, y) in [("0", 0), ("1", 1), ("4", 2)] {
            assert_eq!(line(x), fraction(y, 1));
        }
    }

    #[test]
    fn a_rate_can_hold_until_the_next_one_is_set() {
        let rates = [("1", "10"), ("5", "20")];
        let rate = |x| at(&rates, x, Between::LastKnown, Outside::HoldEnds);
        for (x, y) in [("0", 10), ("4.99", 10), ("5", 20), ("99", 20)] {
            assert_eq!(rate(x), fraction(y, 1), "{x}");
        }
    }

    #[test]
    fn repeated_points_no_points_and_places_beyond_them_are_refused() {
        let line =
            |points: &[(&str, &str)], x| at(points, x, Between::StraightLine, Outside::Refuse);
        assert_eq!(line(&[], "0"), Err(ValidationError::Missing.into()));
        for points in [[("1", "1"), ("1.0", "2")], [("2", "1"), ("1", "2")]] {
            assert_eq!(line(&points, "1"), Err(ValidationError::Conflict.into()));
        }
        for x in ["-0.1", "1.1"] {
            let beyond = line(&[("0", "0"), ("1", "1")], x);
            assert_eq!(beyond, Err(ValidationError::OutOfRange.into()));
        }
    }
}
