//! Sharing a quantity out.

use vimbai_common::numeric::fractions::Rational;
use vimbai_common::validation::WorkBudget;

use super::Quantity;
use crate::UnitError;

impl Quantity {
    /// Shares in the proportions of `weights`, each a whole number of `steps`, that together are exactly this quantity.
    ///
    /// Each share is first cut down to whole steps. The steps left over go one by one to the shares that lost the most, and between
    /// equals to the first. When the quantity itself is not a whole number of steps, it is refused.
    pub fn shared(
        &self,
        weights: &[Rational],
        step: &Self,
        budget: &mut WorkBudget,
    ) -> Result<Vec<Self>, UnitError> {
        let nothing = Rational::from_integer(0.into());
        let wrong = |what: &str| Err(UnitError::InvalidContext(what.to_owned()));
        if weights.iter().any(|one| one.numerator() < &0.into()) || self.is_negative() {
            return wrong("a share cannot be below nothing");
        }
        let mut total = nothing;
        for weight in weights {
            total = total.plus(weight, budget)?;
        }
        if total.numerator() == &0.into() {
            return wrong("it was not said who gets a share");
        }
        let step = step.convert(self.unit(), budget)?;
        if step.is_negative() || step.is_zero() {
            return wrong("the smallest part has to be more than nothing");
        }
        let steps = self.value().over(step.value(), budget)?;
        if steps.denominator() != &1.into() {
            return wrong("the quantity cannot be shared in parts of this size");
        }
        let mut shares = Vec::with_capacity(weights.len());
        let mut left = steps.numerator().clone();
        for (place, weight) in weights.iter().enumerate() {
            let exact = steps.times(weight, budget)?.over(&total, budget)?;
            let whole = exact.numerator() / exact.denominator();
            left -= &whole;
            let lost = exact.minus(&Rational::from_integer(whole.clone()), budget)?;
            shares.push((place, whole, lost));
        }
        let mut order: Vec<usize> = (0..shares.len()).collect();
        let mut failed = None;
        order.sort_by(|&one, &other| {
            let compared = shares[other].2.compare(&shares[one].2, budget);
            compared.unwrap_or_else(|error| {
                failed.get_or_insert(error);
                std::cmp::Ordering::Equal
            })
        });
        if let Some(error) = failed {
            return Err(error.into());
        }
        for place in order {
            if left == 0.into() {
                break;
            }
            shares[place].1 += 1;
            left -= 1;
        }
        shares
            .into_iter()
            .map(|(_, whole, _)| step.scaled(&Rational::from_integer(whole), budget))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::{budget, of};

    fn weights(all: &[i64]) -> Vec<Rational> {
        all.iter()
            .map(|&one| Rational::from_integer(one.into()))
            .collect()
    }

    #[test]
    fn the_shares_are_together_the_whole() {
        let shares = of("1", "m")
            .shared(&weights(&[1, 1, 1]), &of("1", "mm"), &mut budget())
            .expect("shares");
        assert_eq!(
            shares,
            [of("0.334", "m"), of("0.333", "m"), of("0.333", "m")]
        );
        let shares = of("10", "item")
            .shared(&weights(&[1, 0, 3]), &of("1", "item"), &mut budget())
            .expect("shares");
        assert_eq!(shares, [of("3", "item"), of("0", "item"), of("7", "item")]);
    }

    #[test]
    fn what_cannot_be_shared_is_refused() {
        let share = |quantity: Quantity, by: &[i64], step: Quantity| {
            quantity.shared(&weights(by), &step, &mut budget())
        };
        assert!(share(of("1.5", "item"), &[1, 1], of("1", "item")).is_err());
        assert!(share(of("1", "m"), &[0, 0], of("1", "mm")).is_err());
        assert!(share(of("1", "m"), &[], of("1", "mm")).is_err());
        assert!(share(of("1", "m"), &[-1, 2], of("1", "mm")).is_err());
        assert!(share(of("1", "m"), &[1], of("0", "mm")).is_err());
        assert!(share(of("1", "m"), &[1], of("1", "g")).is_err());
    }
}
