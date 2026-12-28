//! Who shares, and by how much.

use std::collections::BTreeSet;

use bigdecimal::num_bigint::{BigInt, Sign};
use bigdecimal::num_traits::{One, Zero};

use crate::errors::{ArithmeticError, CommonError, ValidationError};
use crate::numeric::decimal::Decimal;
use crate::numeric::integer::{checked_add, exact_integer};
use crate::numeric::precision::Scale;
use crate::validation::{WorkBudget, WorkCost};

/// Recipients and their weights, in the order given. The weights are kept as whole numbers in the same proportion.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Weights {
    entries: Vec<(String, BigInt)>,
    total: BigInt,
}

impl Weights {
    /// Refused: no recipients, a recipient without a name or named twice, a weight below nothing, and weights that are all
    /// nothing. For equal shares ask for [`Weights::even`]; it is never assumed.
    pub fn new(
        weights: Vec<(String, Decimal)>,
        budget: &mut WorkBudget,
    ) -> Result<Self, CommonError> {
        let most_places = weights
            .iter()
            .map(|(_, weight)| weight.scale())
            .fold(Scale::WHOLE, Scale::max);
        let mut entries = Vec::new();
        for (recipient, weight) in weights {
            if weight.sign() == Sign::Minus {
                return Err(ValidationError::OutOfRange.into());
            }
            let places = weight.scale().minus(most_places)?;
            let raised = Decimal::from_parts(weight.coefficient().into_owned(), places);
            entries.push((recipient, exact_integer(&raised, budget)?));
        }
        Self::checked(entries, budget)
    }

    /// The same share for everyone, apart from cents that do not divide.
    pub fn even(recipients: Vec<String>, budget: &mut WorkBudget) -> Result<Self, CommonError> {
        let entries = recipients.into_iter().map(|name| (name, BigInt::one()));
        Self::checked(entries.collect(), budget)
    }

    fn checked(
        entries: Vec<(String, BigInt)>,
        budget: &mut WorkBudget,
    ) -> Result<Self, CommonError> {
        if entries.is_empty() {
            return Err(ValidationError::Missing.into());
        }
        budget.charge_each(entries.len(), WorkCost::work(1))?;
        let mut seen = BTreeSet::new();
        let mut total = BigInt::zero();
        for (recipient, weight) in &entries {
            if recipient.trim().is_empty() {
                return Err(ValidationError::Missing.into());
            }
            if !seen.insert(recipient) {
                return Err(ValidationError::Conflict.into());
            }
            total = checked_add(&total, weight, budget)?;
        }
        if total.is_zero() {
            return Err(ArithmeticError::Undefined.into());
        }
        Ok(Weights { entries, total })
    }

    pub(super) fn entries(&self) -> &[(String, BigInt)] {
        &self.entries
    }

    pub(super) fn total(&self) -> &BigInt {
        &self.total
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::numeric::decimal::parse_decimal;

    fn budget() -> WorkBudget {
        WorkBudget::new(WorkCost {
            work: 100_000,
            bytes: 100_000,
        })
    }

    fn weights(given: &[(&str, &str)]) -> Result<Weights, CommonError> {
        let given = given.iter().map(|(name, weight)| {
            let weight = parse_decimal(weight, &mut budget()).expect("a weight");
            (name.to_string(), weight)
        });
        Weights::new(given.collect(), &mut budget())
    }

    #[test]
    fn weights_that_make_no_sense_are_refused() {
        let missing = Err(ValidationError::Missing.into());
        assert_eq!(weights(&[]), missing);
        assert_eq!(weights(&[(" ", "1")]), missing);
        assert_eq!(
            weights(&[("a", "1"), ("a", "2")]),
            Err(ValidationError::Conflict.into())
        );
        assert_eq!(
            weights(&[("a", "3"), ("b", "-1")]),
            Err(ValidationError::OutOfRange.into())
        );
        assert_eq!(
            weights(&[("a", "0"), ("b", "0.00")]),
            Err(ArithmeticError::Undefined.into())
        );
    }

    #[test]
    fn weights_with_different_places_keep_their_proportion() {
        assert_eq!(
            weights(&[("a", "0.5"), ("b", "0.25"), ("c", "1")]),
            weights(&[("a", "50"), ("b", "25"), ("c", "100")])
        );
    }
}
