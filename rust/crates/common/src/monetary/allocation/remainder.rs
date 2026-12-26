//! Giving out the units that do not divide.

use bigdecimal::num_bigint::BigInt;
use bigdecimal::num_traits::ToPrimitive;

use super::proportional::ExactShare;
use super::Weights;
use crate::errors::{ArithmeticError, CommonError};
use crate::numeric::integer::{checked_subtract, words};
use crate::validation::{WorkBudget, WorkCost};

/// One unit each to the largest leftovers. Equal leftovers go by the recipient's name, so the order the recipients were listed in
/// never changes who gets the cent.
pub(super) fn give_out(
    units: &BigInt,
    shares: Vec<ExactShare>,
    weights: &Weights,
    budget: &mut WorkBudget,
) -> Result<Vec<BigInt>, CommonError> {
    let mut undivided = units.clone();
    for share in &shares {
        undivided = checked_subtract(&undivided, &share.whole, budget)?;
    }
    // every leftover is less than one unit, so there are fewer undivided units than recipients
    let extra = undivided.to_usize().ok_or(ArithmeticError::Overflow)?;

    let comparisons = u64::from(usize::BITS - shares.len().leading_zeros());
    let each = comparisons.saturating_mul(words(weights.total()));
    budget.charge_each(shares.len(), WorkCost::work(each))?;
    let mut order: Vec<usize> = (0..shares.len()).collect();
    let name = |at: usize| &weights.entries()[at].0;
    order.sort_by(|&a, &b| {
        let larger_first = shares[b].left.cmp(&shares[a].left);
        larger_first.then_with(|| name(a).cmp(name(b)))
    });

    let mut given: Vec<BigInt> = shares.into_iter().map(|share| share.whole).collect();
    for at in order.into_iter().take(extra) {
        given[at] += 1;
    }
    Ok(given)
}
