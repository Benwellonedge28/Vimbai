//! Splitting a table into two that are easy to solve with.

use bigdecimal::num_bigint::Sign;

use super::Matrix;
use crate::errors::CommonError;
use crate::numeric::fractions::Rational;
use crate::validation::{WorkBudget, WorkCost};

/// The rows of a table in another order, as `lower` times `upper`. Everything is exact.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Decomposition {
    /// Which row of the table comes first, second and so on.
    order: Vec<usize>,
    /// Ones on the diagonal and nothing above it.
    lower: Matrix<Rational>,
    /// Each row starts further to the right than the one above it.
    upper: Matrix<Rational>,
    /// The column where each row of `upper` that is not empty starts.
    starts: Vec<usize>,
}

impl Decomposition {
    pub fn order(&self) -> &[usize] {
        &self.order
    }

    pub fn lower(&self) -> &Matrix<Rational> {
        &self.lower
    }

    pub fn upper(&self) -> &Matrix<Rational> {
        &self.upper
    }

    pub fn starts(&self) -> &[usize] {
        &self.starts
    }

    /// How many of the rows say something new. It is counted from exact numbers, so it is certain.
    pub fn rank(&self) -> usize {
        self.starts.len()
    }
}

/// Split by taking multiples of one row from those below it. The row used is the first that is not zero in that column:
/// choosing the largest helps only where numbers are rounded, and here none are.
pub fn decompose(a: &Matrix, budget: &mut WorkBudget) -> Result<Decomposition, CommonError> {
    let (rows, columns) = (a.shape().rows(), a.shape().columns());
    let cells = rows.saturating_mul(columns.saturating_add(rows));
    let cell = WorkCost {
        work: 1,
        bytes: size_of::<Rational>() as u64,
    };
    budget.charge_each(cells, cell)?;
    let mut upper: Vec<Vec<Rational>> = Vec::new();
    for row in a.rows() {
        let row = row.iter().map(|v| Rational::from_decimal(v, budget));
        upper.push(row.collect::<Result<_, _>>()?);
    }
    let whole = |value: i64| Rational::from_integer(value.into());
    // the multiples taken so far, for each row
    let mut lower: Vec<Vec<Rational>> = vec![Vec::new(); rows];
    let mut order: Vec<usize> = (0..rows).collect();
    let mut starts = Vec::new();
    for column in 0..columns {
        let top = starts.len();
        let is_zero = |row: &[Rational]| row[column].numerator().sign() == Sign::NoSign;
        let Some(found) = (top..rows).find(|row| !is_zero(&upper[*row])) else {
            continue;
        };
        upper.swap(top, found);
        lower.swap(top, found);
        order.swap(top, found);
        let (above, below) = upper.split_at_mut(top + 1);
        let used = &above[top];
        for (row, taken) in below.iter_mut().zip(&mut lower[top + 1..]) {
            let multiple = row[column].over(&used[column], budget)?;
            for (value, used) in row.iter_mut().zip(used).skip(column) {
                *value = value.minus(&multiple.times(used, budget)?, budget)?;
            }
            taken.push(multiple);
        }
        starts.push(column);
    }
    for (place, row) in lower.iter_mut().enumerate() {
        row.resize(place, whole(0));
        row.push(whole(1));
        row.resize(rows, whole(0));
    }
    let lower = lower.into_iter().flatten().collect();
    let upper = upper.into_iter().flatten().collect();
    Ok(Decomposition {
        order,
        lower: Matrix::new(rows, rows, lower, budget)?,
        upper: Matrix::new(rows, columns, upper, budget)?,
        starts,
    })
}

#[cfg(test)]
mod tests {
    use super::super::matrix::tests::table;
    use super::*;
    use crate::errors::ResourceError;
    use crate::numeric::approximation::tests::budget;

    /// Multiply the two parts and compare with the rows they came from.
    fn comes_back(a: &Matrix) -> Decomposition {
        let parts = decompose(a, &mut budget()).expect("split");
        for (left, from) in parts.lower().rows().zip(parts.order()) {
            for column in 0..a.shape().columns() {
                let mut sum = Rational::from_integer(0.into());
                for (multiple, row) in left.iter().zip(parts.upper().rows()) {
                    let product = multiple.times(&row[column], &mut budget());
                    sum = sum
                        .plus(&product.expect("a product"), &mut budget())
                        .expect("a sum");
                }
                let original = a.get(*from, column).expect("a value");
                assert_eq!(Rational::from_decimal(original, &mut budget()), Ok(sum));
            }
        }
        parts
    }

    #[test]
    fn the_two_parts_multiply_back_to_the_table() {
        let same = comes_back(&table(&[["1", "0"], ["0", "1"]]));
        assert_eq!((same.rank(), same.order()), (2, &[0, 1][..]));
        assert_eq!(same.lower(), same.upper());
        // the first row starts with nothing, so another has to be used; a third keeps every digit
        let parts = comes_back(&table(&[
            ["0", "2", "1"],
            ["3", "1", "0.1"],
            ["1", "1", "7"],
        ]));
        assert_eq!((parts.rank(), parts.order()), (3, &[1, 0, 2][..]));
        comes_back(&table(&[["1", "2", "3"], ["2", "4", "7"]]));
    }

    #[test]
    fn rows_that_repeat_do_not_count() {
        let parts = comes_back(&table(&[["1", "2"], ["2", "4"], ["-0.5", "-1"]]));
        assert_eq!((parts.rank(), parts.starts()), (1, &[0][..]));
        assert_eq!(comes_back(&table(&[["0", "0"]])).rank(), 0);
        // in rounded numbers these two rows look the same
        let near = table(&[["1", "1"], ["1", "1.0000000000000000000000001"]]);
        assert_eq!(comes_back(&near).rank(), 2);
    }

    #[test]
    fn a_split_too_large_for_the_budget_is_refused() {
        let mut small = WorkBudget::new(WorkCost {
            work: 5,
            bytes: 10_000,
        });
        let refused = decompose(&table(&[["1", "2"], ["3", "4"]]), &mut small);
        assert_eq!(refused, Err(ResourceError::WorkExceeded.into()));
    }
}
