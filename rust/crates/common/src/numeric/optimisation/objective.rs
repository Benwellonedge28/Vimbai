//! What has to be as small or as large as possible.

use crate::errors::CommonError;
use crate::numeric::approximation::Enclosure;
use crate::numeric::decimal::Decimal;
use crate::validation::WorkBudget;

/// A formula that takes a range for each number and gives a range with every answer in it. One that is written with
/// [`Enclosure::plus`], [`minus`](Enclosure::minus), [`times`](Enclosure::times) and [`squared`](Enclosure::squared) does so by itself.
///
/// All the proofs here rest on that promise.
pub type RangeFunction<'a> =
    dyn Fn(&[Enclosure], &mut WorkBudget) -> Result<Enclosure, CommonError> + 'a;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Direction {
    Smallest,
    Largest,
}

pub struct Objective<'a> {
    pub direction: Direction,
    /// Which version of the formula this is. The answer repeats it.
    pub edition: String,
    pub function: &'a RangeFunction<'a>,
}

/// The formula at one point. A point where it has no answer is an error.
pub fn evaluate_objective(
    objective: &Objective,
    at: &[Decimal],
    budget: &mut WorkBudget,
) -> Result<Enclosure, CommonError> {
    let point: Vec<Enclosure> = at.iter().cloned().map(Enclosure::exact).collect();
    (objective.function)(&point, budget)
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;
    use crate::errors::{ArithmeticError, ResourceError};
    use crate::numeric::approximation::tests::{budget, d};
    use crate::validation::WorkCost;

    /// `(x - 2)^2`
    pub fn away_from_two(
        x: &[Enclosure],
        budget: &mut WorkBudget,
    ) -> Result<Enclosure, CommonError> {
        x[0].minus(&Enclosure::exact(d("2")), budget)?
            .squared(budget)
    }

    pub fn smallest<'a>(function: &'a RangeFunction<'a>) -> Objective<'a> {
        Objective {
            direction: Direction::Smallest,
            edition: "test-1".to_string(),
            function,
        }
    }

    #[test]
    fn the_formula_is_worked_out_at_a_point() {
        let objective = smallest(&away_from_two);
        let at = |x: &str, budget: &mut WorkBudget| evaluate_objective(&objective, &[d(x)], budget);
        let answer = at("3", &mut budget()).expect("an answer");
        assert_eq!((answer.lower(), answer.upper()), (&d("1"), &d("1")));
        let mut nothing = WorkBudget::new(WorkCost::default());
        assert_eq!(
            at("3", &mut nothing),
            Err(ResourceError::WorkExceeded.into())
        );
    }

    #[test]
    fn a_point_outside_the_formula_is_an_error() {
        let nowhere = |_: &[Enclosure], _: &mut WorkBudget| Err(ArithmeticError::Undefined.into());
        let refused = evaluate_objective(&smallest(&nowhere), &[d("1")], &mut budget());
        assert_eq!(refused, Err(ArithmeticError::Undefined.into()));
    }
}
