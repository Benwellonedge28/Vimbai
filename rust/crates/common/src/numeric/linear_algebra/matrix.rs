//! A table of numbers.

use std::slice::ChunksExact;

use super::{validate_shape, MatrixShape};
use crate::errors::{CommonError, ValidationError};
use crate::numeric::decimal::{add_decimal, multiply_decimal, Decimal};
use crate::validation::{WorkBudget, WorkCost};

/// Rows of the same length, one after the other. It holds decimals, or fractions, or answers with two ends.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Matrix<T = Decimal> {
    shape: MatrixShape,
    values: Vec<T>,
}

impl<T> Matrix<T> {
    /// The values are given row by row.
    pub fn new(
        rows: usize,
        columns: usize,
        values: Vec<T>,
        budget: &mut WorkBudget,
    ) -> Result<Self, CommonError> {
        let shape = validate_shape(rows, columns, values.len(), budget)?;
        Ok(Matrix { shape, values })
    }

    pub fn shape(&self) -> MatrixShape {
        self.shape
    }

    /// Counted from zero.
    pub fn get(&self, row: usize, column: usize) -> Option<&T> {
        self.rows().nth(row)?.get(column)
    }

    pub fn rows(&self) -> ChunksExact<'_, T> {
        self.values.chunks_exact(self.shape.columns())
    }
}

/// Multiply two tables. The answer is exact, so there is nothing to round and no precision to ask for.
pub fn multiply(a: &Matrix, b: &Matrix, budget: &mut WorkBudget) -> Result<Matrix, CommonError> {
    if a.shape.columns() != b.shape.rows() {
        return Err(ValidationError::Conflict.into());
    }
    let (rows, columns) = (a.shape.rows(), b.shape.columns());
    let size = WorkCost {
        work: 1,
        bytes: size_of::<Decimal>() as u64,
    };
    // the whole table is paid for before any of it is made
    budget.charge_each(rows.saturating_mul(columns), size)?;
    let mut values = Vec::new();
    for row in a.rows() {
        for column in 0..columns {
            let mut sum = Decimal::from_integer(0);
            for (left, below) in row.iter().zip(b.rows()) {
                let product = multiply_decimal(left, &below[column], budget)?;
                sum = add_decimal(&sum, &product, budget)?;
            }
            values.push(sum);
        }
    }
    Matrix::new(rows, columns, values, budget)
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;
    use crate::errors::ResourceError;
    use crate::numeric::approximation::tests::{budget, d};

    pub fn table<const C: usize>(rows: &[[&str; C]]) -> Matrix {
        let values = rows.iter().flatten().map(|text| d(text)).collect();
        Matrix::new(rows.len(), C, values, &mut budget()).expect("full")
    }

    #[test]
    fn rows_meet_columns() {
        let product = |a: &Matrix, b: &Matrix| multiply(a, b, &mut budget());
        let row = table(&[["1", "2"]]);
        let column = table(&[["3"], ["4"]]);
        assert_eq!(product(&row, &column), Ok(table(&[["11"]])));
        assert_eq!(product(&column, &row), Ok(table(&[["3", "6"], ["4", "8"]])));
        assert_eq!(product(&row, &row), Err(ValidationError::Conflict.into()));

        let long = table(&[["0.1", "12345678901234567890.12"], ["-3", "0"]]);
        let same = table(&[["1", "0"], ["0", "1"]]);
        assert_eq!(product(&long, &same), Ok(long.clone()));
        assert_eq!(product(&same, &long), Ok(long.clone()));
        assert_eq!(long.get(1, 0), Some(&d("-3")));
        assert_eq!((long.get(2, 0), long.get(0, 2)), (None, None));
    }

    #[test]
    fn a_table_too_large_for_the_budget_is_not_made() {
        let row = table(&[["1", "2"]]);
        let column = table(&[["3"], ["4"]]);
        let mut small = WorkBudget::new(WorkCost {
            work: 1_000,
            bytes: size_of::<Decimal>() as u64 * 3,
        });
        let refused = multiply(&column, &row, &mut small);
        assert_eq!(refused, Err(ResourceError::MemoryExceeded.into()));
    }
}
