//! The rate of change of one answer by each number that goes in.

use super::Dual;
use crate::errors::CommonError;
use crate::numeric::approximation::Enclosure;
use crate::numeric::decimal::Decimal;
use crate::numeric::precision::PrecisionContext;
use crate::validation::WorkBudget;

/// One rate for each number in `at`, in the same order. The function is worked out once for each of them.
pub fn gradient(
    function: impl Fn(&[Dual], &mut WorkBudget) -> Result<Dual, CommonError>,
    at: &[Decimal],
    context: &PrecisionContext,
    budget: &mut WorkBudget,
) -> Result<Vec<Enclosure>, CommonError> {
    let mut rates = Vec::new();
    for moved in 0..at.len() {
        let answer = function(&inputs(at, [Some(moved), None], budget)?, budget)?;
        rates.push(Enclosure::of_fraction(answer.rate(), context, budget)?);
    }
    Ok(rates)
}

/// The numbers that go in, with the place of the first and of the second one that is moved.
pub(super) fn inputs(
    at: &[Decimal],
    moved: [Option<usize>; 2],
    budget: &mut WorkBudget,
) -> Result<Vec<Dual>, CommonError> {
    at.iter()
        .enumerate()
        .map(|(place, value)| Dual::moving(value, moved.map(|m| m == Some(place)), budget))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::super::scalar::tests::digits;
    use super::*;
    use crate::numeric::approximation::tests::{budget, d};

    #[test]
    fn each_rate_stands_where_its_number_stood() {
        // x^2 + 3y, and the same with the two the other way round
        let rates = |x: usize, y: usize, at: [&str; 2]| {
            let function = move |v: &[Dual], budget: &mut WorkBudget| {
                let three = Dual::constant(&d("3"), budget)?;
                v[x].times(&v[x], budget)?
                    .plus(&three.times(&v[y], budget)?, budget)
            };
            gradient(function, &at.map(d), &digits(10), &mut budget()).expect("two rates")
        };
        let exactly = |rates: [&str; 2]| rates.map(|rate| Enclosure::exact(d(rate))).to_vec();
        assert_eq!(rates(0, 1, ["2", "1"]), exactly(["4", "3"]));
        assert_eq!(rates(1, 0, ["1", "2"]), exactly(["3", "4"]));
    }
}
