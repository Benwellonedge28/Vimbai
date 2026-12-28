//! The rate of change of several answers by each number that goes in.

use super::gradient::inputs;
use super::Dual;
use crate::errors::{CommonError, ValidationError};
use crate::numeric::approximation::Enclosure;
use crate::numeric::decimal::Decimal;
use crate::numeric::linear_algebra::Matrix;
use crate::numeric::precision::PrecisionContext;
use crate::validation::WorkBudget;

/// A row for each answer and a column for each number that goes in. A function that gives another number of answers the next
/// time is refused.
pub fn jacobian(
    function: impl Fn(&[Dual], &mut WorkBudget) -> Result<Vec<Dual>, CommonError>,
    at: &[Decimal],
    context: &PrecisionContext,
    budget: &mut WorkBudget,
) -> Result<Matrix<Enclosure>, CommonError> {
    let mut columns: Vec<Vec<Enclosure>> = Vec::new();
    for moved in 0..at.len() {
        let answers = function(&inputs(at, [Some(moved), None], budget)?, budget)?;
        if columns
            .first()
            .is_some_and(|first| first.len() != answers.len())
        {
            return Err(ValidationError::Conflict.into());
        }
        let rates = answers
            .iter()
            .map(|answer| Enclosure::of_fraction(answer.rate(), context, budget));
        columns.push(rates.collect::<Result<_, _>>()?);
    }
    let answers = columns.first().map_or(0, Vec::len);
    let by_row = (0..answers).flat_map(|row| columns.iter().map(move |column| column[row].clone()));
    Matrix::new(answers, at.len(), by_row.collect(), budget)
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;

    use super::super::scalar::tests::digits;
    use super::*;
    use crate::numeric::approximation::tests::{budget, d};

    fn rows(matrix: &Matrix<Enclosure>) -> Vec<Vec<Decimal>> {
        let row = |row: &[Enclosure]| row.iter().map(|rate| rate.lower().clone()).collect();
        matrix.rows().map(row).collect()
    }

    #[test]
    fn answers_go_down_and_inputs_go_across() {
        let both = |v: &[Dual], budget: &mut WorkBudget| {
            Ok(vec![v[0].plus(&v[1], budget)?, v[0].times(&v[1], budget)?])
        };
        let square = jacobian(both, &[d("2"), d("3")], &digits(10), &mut budget());
        let expected = [["1", "1"], ["3", "2"]].map(|row| row.map(d).to_vec());
        assert_eq!(rows(&square.expect("two by two")), expected);

        let first = |v: &[Dual], budget: &mut WorkBudget| Ok(vec![v[0].times(&v[1], budget)?]);
        let wide = jacobian(first, &[d("2"), d("3")], &digits(10), &mut budget());
        assert_eq!(rows(&wide.expect("one by two")), [["3", "2"].map(d)]);
    }

    #[test]
    fn a_function_that_changes_its_number_of_answers_is_refused() {
        let calls = Cell::new(0);
        let changing = |v: &[Dual], _: &mut WorkBudget| {
            calls.set(calls.get() + 1);
            Ok(vec![v[0].clone(); calls.get()])
        };
        let refused = jacobian(changing, &[d("2"), d("3")], &digits(10), &mut budget());
        assert_eq!(refused, Err(ValidationError::Conflict.into()));
    }
}
