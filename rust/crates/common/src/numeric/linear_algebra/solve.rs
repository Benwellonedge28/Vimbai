//! Several equations solved at once.

use bigdecimal::num_bigint::Sign;

use super::{decompose, Matrix};
use crate::errors::{CommonError, ValidationError};
use crate::numeric::approximation::Enclosure;
use crate::numeric::decimal::Decimal;
use crate::numeric::fractions::Rational;
use crate::numeric::precision::PrecisionContext;
use crate::validation::WorkBudget;

/// What the equations say. All three are certain, because nothing is rounded before the end.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LinearSolution {
    /// One number for each column.
    Unique(Vec<Enclosure>),
    /// The equations contradict each other.
    None,
    /// The equations leave some of the numbers open.
    Many { equations: usize, unknowns: usize },
}

/// Find the numbers that, multiplied with each row of `a`, give `b`.
pub fn solve(
    a: &Matrix,
    b: &[Decimal],
    context: &PrecisionContext,
    budget: &mut WorkBudget,
) -> Result<LinearSolution, CommonError> {
    if a.shape().rows() != b.len() {
        return Err(ValidationError::Conflict.into());
    }
    let parts = decompose(a, budget)?;
    // first with the lower part, from the top
    let mut middle: Vec<Rational> = Vec::new();
    for (row, from) in parts.lower().rows().zip(parts.order()) {
        let wanted = Rational::from_decimal(&b[*from], budget)?;
        middle.push(without(wanted, row, &middle, budget)?);
    }
    let rank = parts.rank();
    if middle[rank..]
        .iter()
        .any(|rest| rest.numerator().sign() != Sign::NoSign)
    {
        return Ok(LinearSolution::None);
    }
    let unknowns = a.shape().columns();
    if rank < unknowns {
        return Ok(LinearSolution::Many {
            equations: rank,
            unknowns,
        });
    }
    // then with the upper part, from the bottom; every column starts a row, so they stand on the diagonal
    let mut found = vec![Rational::from_integer(0.into()); unknowns];
    for (place, (row, wanted)) in parts
        .upper()
        .rows()
        .zip(middle)
        .enumerate()
        .take(rank)
        .rev()
    {
        let after = place + 1;
        let left = without(wanted, &row[after..], &found[after..], budget)?;
        found[place] = left.over(&row[place], budget)?;
    }
    let found = found
        .iter()
        .map(|value| Enclosure::of_fraction(value, context, budget));
    Ok(LinearSolution::Unique(found.collect::<Result<_, _>>()?))
}

/// What is left of `wanted` after the numbers that are known.
fn without(
    wanted: Rational,
    row: &[Rational],
    known: &[Rational],
    budget: &mut WorkBudget,
) -> Result<Rational, CommonError> {
    let mut left = wanted;
    for (multiple, value) in row.iter().zip(known) {
        left = left.minus(&multiple.times(value, budget)?, budget)?;
    }
    Ok(left)
}

#[cfg(test)]
mod tests {
    use std::num::NonZeroU32;

    use super::super::matrix::tests::table;
    use super::*;
    use crate::numeric::approximation::tests::{budget, d};
    use crate::numeric::rounding::RoundingMode;

    fn solved<const N: usize>(a: &Matrix, b: [&str; N]) -> Result<LinearSolution, CommonError> {
        let context = PrecisionContext {
            digits: NonZeroU32::new(6).expect("six"),
            rounding: RoundingMode::HalfEven,
        };
        solve(a, &b.map(d), &context, &mut budget())
    }

    fn exactly<const N: usize>(values: [&str; N]) -> Result<LinearSolution, CommonError> {
        let values = values.map(|value| Enclosure::exact(d(value)));
        Ok(LinearSolution::Unique(values.to_vec()))
    }

    #[test]
    fn one_answer_is_found_exactly() {
        let diagonal = table(&[["2", "0"], ["0", "3"]]);
        assert_eq!(solved(&diagonal, ["4", "9"]), exactly(["2", "3"]));
        // two people share costs: x + y = 100 and x - y = 20, given in either order and once too often
        let shares = table(&[["0", "2"], ["1", "1"], ["1", "-1"]]);
        assert_eq!(solved(&shares, ["80", "100", "20"]), exactly(["60", "40"]));
    }

    #[test]
    fn a_third_lies_between_two_decimals() {
        let Ok(LinearSolution::Unique(found)) = solved(&table(&[["3"]]), ["1"]) else {
            panic!("one answer");
        };
        assert_eq!(found[0].lower(), &d("0.333333"));
        assert_eq!(found[0].upper(), &d("0.333334"));
    }

    #[test]
    fn a_contradiction_is_not_the_same_as_too_few_equations() {
        let twice = table(&[["1", "2"], ["2", "4"]]);
        assert_eq!(solved(&twice, ["3", "7"]), Ok(LinearSolution::None));
        let many = LinearSolution::Many {
            equations: 1,
            unknowns: 2,
        };
        assert_eq!(solved(&twice, ["3", "6"]), Ok(many));
        let refused = solved(&twice, ["3"]);
        assert_eq!(refused, Err(ValidationError::Conflict.into()));
    }
}
