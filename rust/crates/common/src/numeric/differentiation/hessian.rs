//! How the rates of change themselves change.

use super::gradient::inputs;
use super::Dual;
use crate::errors::CommonError;
use crate::numeric::approximation::Enclosure;
use crate::numeric::decimal::Decimal;
use crate::numeric::linear_algebra::Matrix;
use crate::numeric::precision::PrecisionContext;
use crate::validation::WorkBudget;

/// In row `i` and column `j`, how the rate by number `i` changes with number `j`. Each is worked out by itself; that the two
/// halves are the same is not assumed.
pub fn hessian(
    function: impl Fn(&[Dual], &mut WorkBudget) -> Result<Dual, CommonError>,
    at: &[Decimal],
    context: &PrecisionContext,
    budget: &mut WorkBudget,
) -> Result<Matrix<Enclosure>, CommonError> {
    let mut changes = Vec::new();
    for row in 0..at.len() {
        for column in 0..at.len() {
            let answer = function(&inputs(at, [Some(row), Some(column)], budget)?, budget)?;
            changes.push(Enclosure::of_fraction(answer.both(), context, budget)?);
        }
    }
    Matrix::new(at.len(), at.len(), changes, budget)
}

#[cfg(test)]
mod tests {
    use super::super::scalar::tests::digits;
    use super::*;
    use crate::errors::ArithmeticError;
    use crate::numeric::approximation::tests::{budget, d};

    fn rows(matrix: &Matrix<Enclosure>) -> Vec<Vec<Decimal>> {
        let row = |row: &[Enclosure]| row.iter().map(|rate| rate.lower().clone()).collect();
        matrix.rows().map(row).collect()
    }

    #[test]
    fn mixed_changes_are_worked_out_too() {
        // x^2 + xy + 2y^2
        let function = |v: &[Dual], budget: &mut WorkBudget| {
            let two = Dual::constant(&d("2"), budget)?;
            let last = two.times(&v[1].to_power(2, budget)?, budget)?;
            let first = v[0].to_power(2, budget)?;
            first
                .plus(&v[0].times(&v[1], budget)?, budget)?
                .plus(&last, budget)
        };
        let changes = hessian(function, &[d("5"), d("-7")], &digits(10), &mut budget());
        let expected = [["2", "1"], ["1", "4"]].map(|row| row.map(d).to_vec());
        assert_eq!(rows(&changes.expect("two by two")), expected);
    }

    #[test]
    fn a_division_bends_and_a_corner_has_no_answer() {
        // x / y at (3, 2): 0 and -1/4, then -1/4 and 2 * 3 / 8
        let ratio = |v: &[Dual], budget: &mut WorkBudget| v[0].over(&v[1], budget);
        let changes = hessian(ratio, &[d("3"), d("2")], &digits(10), &mut budget());
        let expected = [["0", "-0.25"], ["-0.25", "0.75"]].map(|row| row.map(d).to_vec());
        assert_eq!(rows(&changes.expect("two by two")), expected);

        let corner = |v: &[Dual], budget: &mut WorkBudget| v[0].abs(budget);
        let refused = hessian(corner, &[d("0")], &digits(10), &mut budget());
        assert_eq!(refused, Err(ArithmeticError::Undefined.into()));
    }
}
