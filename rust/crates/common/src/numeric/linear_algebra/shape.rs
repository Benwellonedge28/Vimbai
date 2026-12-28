//! How many rows and columns a table has.

use crate::errors::{CommonError, ResourceError, ValidationError};
use crate::validation::{WorkBudget, WorkCost};

/// Rows and columns that were checked against the number of values. Neither is ever zero.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MatrixShape {
    rows: usize,
    columns: usize,
}

impl MatrixShape {
    pub fn rows(self) -> usize {
        self.rows
    }

    pub fn columns(self) -> usize {
        self.columns
    }
}

/// Check that `values` numbers fill a table of this shape. A table without rows or columns is refused, because it cannot be
/// told apart from one that was forgotten.
pub fn validate_shape(
    rows: usize,
    columns: usize,
    values: usize,
    budget: &mut WorkBudget,
) -> Result<MatrixShape, CommonError> {
    budget.charge(WorkCost::work(1))?;
    if rows == 0 || columns == 0 {
        return Err(ValidationError::OutOfRange.into());
    }
    let wanted = rows
        .checked_mul(columns)
        .ok_or(ResourceError::CostOverflow)?;
    if wanted != values {
        return Err(ValidationError::Conflict.into());
    }
    Ok(MatrixShape { rows, columns })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::numeric::approximation::tests::budget;

    #[test]
    fn the_values_have_to_fill_the_table() {
        let shape = |rows, columns, values| validate_shape(rows, columns, values, &mut budget());
        assert_eq!(shape(2, 3, 6).map(|s| (s.rows(), s.columns())), Ok((2, 3)));
        assert_eq!(shape(2, 3, 5), Err(ValidationError::Conflict.into()));
        assert_eq!(shape(0, 3, 0), Err(ValidationError::OutOfRange.into()));
        assert_eq!(
            shape(usize::MAX, 2, 5),
            Err(ResourceError::CostOverflow.into())
        );
    }
}
