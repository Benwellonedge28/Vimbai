//! Each recipient's exact share, before any cent is given out.

use bigdecimal::num_bigint::BigInt;

use super::Weights;
use crate::errors::CommonError;
use crate::numeric::integer::{checked_divide, checked_multiply};
use crate::validation::WorkBudget;

/// The whole units in a share, and what is left over in parts of a unit. The parts are counted out of the weights' total, so two
/// shares' leftovers can be compared directly.
pub(super) struct ExactShare {
    pub whole: BigInt,
    pub left: BigInt,
}

/// `units` in proportion to the weights. The units are not below nothing.
pub(super) fn exact_shares(
    units: &BigInt,
    weights: &Weights,
    budget: &mut WorkBudget,
) -> Result<Vec<ExactShare>, CommonError> {
    weights
        .entries()
        .iter()
        .map(|(_, weight)| {
            let product = checked_multiply(units, weight, budget)?;
            let (whole, left) = checked_divide(&product, weights.total(), budget)?;
            Ok(ExactShare { whole, left })
        })
        .collect()
}
