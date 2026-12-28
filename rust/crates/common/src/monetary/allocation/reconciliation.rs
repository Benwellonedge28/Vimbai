//! Sharing out an amount, and proving that nothing was lost.

use bigdecimal::num_bigint::Sign;
use bigdecimal::num_traits::Signed;

use super::proportional::exact_shares;
use super::remainder::give_out;
use super::Weights;
use crate::errors::{CommonError, ValidationError};
use crate::monetary::arithmetic::sum;
use crate::monetary::conversion::{quantize_amount, QuantizedAmount};
use crate::monetary::representation::CurrencyAmount;
use crate::numeric::decimal::Decimal;
use crate::numeric::integer::{checked_divide, checked_multiply};
use crate::numeric::rounding::QuantizationPolicy;
use crate::validation::WorkBudget;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Share {
    pub recipient: String,
    pub amount: CurrencyAmount,
}

/// The shares, in the order the recipients were given, and the amount they add up to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Allocation {
    shares: Vec<Share>,
    shared: QuantizedAmount,
}

impl Allocation {
    pub fn shares(&self) -> &[Share] {
        &self.shares
    }

    /// What was shared out. When the original was not a whole number of steps, such as half a cent, its residual is what nobody
    /// received; the caller decides what becomes of it.
    pub fn shared(&self) -> &QuantizedAmount {
        &self.shared
    }
}

/// Share an amount out by weight, in steps such as one cent. The shares add up to the amount rounded to that step.
///
/// An amount below nothing is shared exactly as the same amount above nothing would be, with the sign turned round.
pub fn allocate(
    amount: &CurrencyAmount,
    weights: &Weights,
    policy: &QuantizationPolicy,
    budget: &mut WorkBudget,
) -> Result<Allocation, CommonError> {
    let shared = quantize_amount(amount, policy, budget)?;
    let target = Decimal::from_money(shared.amount().amount())?;
    let negative = target.sign() == Sign::Minus;
    let step = policy.step();
    // the target was rounded to the step, and has the step's decimal places
    let (units, _) = checked_divide(&target.coefficient().abs(), &step.coefficient(), budget)?;

    let exact = exact_shares(&units, weights, budget)?;
    let given = give_out(&units, exact, weights, budget)?;
    let mut shares = Vec::with_capacity(given.len());
    for ((recipient, _), units) in weights.entries().iter().zip(given) {
        let size = checked_multiply(&units, &step.coefficient(), budget)?;
        let size = if negative { -size } else { size };
        shares.push(Share {
            recipient: recipient.clone(),
            amount: amount.with(Decimal::from_parts(size, step.scale())),
        });
    }
    let allocation = Allocation { shares, shared };
    reconcile(&allocation, budget)?;
    Ok(allocation)
}

/// Add the shares up again. A difference is an error, and no share is handed out.
fn reconcile(allocation: &Allocation, budget: &mut WorkBudget) -> Result<(), CommonError> {
    let shared = allocation.shared.amount();
    let amounts = allocation.shares.iter().map(|share| &share.amount);
    if sum(shared.currency(), amounts, budget)? == *shared {
        Ok(())
    } else {
        Err(ValidationError::Failed.into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::monetary::representation::CurrencyId;
    use crate::numeric::decimal::parse_decimal;
    use crate::numeric::rounding::RoundingMode;
    use crate::validation::WorkCost;
    use crate::Money;

    fn budget(size: u64) -> WorkBudget {
        WorkBudget::new(WorkCost {
            work: size,
            bytes: size,
        })
    }

    fn dollars(text: &str) -> CurrencyAmount {
        CurrencyAmount::new(
            Money::parse(text).expect("an amount"),
            CurrencyId::new("USD").expect("a currency"),
        )
    }

    fn cents() -> QuantizationPolicy {
        steps("0.01")
    }

    fn steps(step: &str) -> QuantizationPolicy {
        let step = parse_decimal(step, &mut budget(1_000)).expect("a step");
        QuantizationPolicy::to_step(step, RoundingMode::HalfEven).expect("above nothing")
    }

    fn weights(given: &[(&str, &str)]) -> Weights {
        let given = given.iter().map(|(name, weight)| {
            let weight = parse_decimal(weight, &mut budget(1_000)).expect("a weight");
            (name.to_string(), weight)
        });
        Weights::new(given.collect(), &mut budget(100_000)).expect("weights")
    }

    fn shares(amount: &str, weights: &Weights, policy: &QuantizationPolicy) -> Vec<String> {
        allocate(&dollars(amount), weights, policy, &mut budget(10_000_000))
            .expect("shared out")
            .shares()
            .iter()
            .map(|share| share.amount.amount().to_string())
            .collect()
    }

    #[test]
    fn a_hundred_between_three_leaves_no_cent_behind() {
        let names = ["a", "b", "c"].map(String::from).to_vec();
        let even = Weights::even(names, &mut budget(1_000)).expect("weights");
        assert_eq!(
            shares("100.00", &even, &cents()),
            ["33.34", "33.33", "33.33"]
        );
        assert_eq!(
            shares("-100.00", &even, &cents()),
            ["-33.34", "-33.33", "-33.33"]
        );
        assert_eq!(shares("0", &even, &cents()), ["0"; 3]);
    }

    #[test]
    fn two_hundred_over_twelve_months_comes_back_to_two_hundred() {
        let months = (1..=12).map(|month| format!("{month:02}")).collect();
        let even = Weights::even(months, &mut budget(1_000)).expect("weights");
        let given = shares("200.00", &even, &cents());
        assert_eq!(given.iter().filter(|share| *share == "16.67").count(), 8);
        assert_eq!(given.iter().filter(|share| *share == "16.66").count(), 4);
    }

    #[test]
    fn the_order_of_the_list_does_not_decide_who_gets_the_cent() {
        let one = weights(&[("ann", "1"), ("ben", "1")]);
        let other = weights(&[("ben", "1"), ("ann", "1")]);
        assert_eq!(shares("0.01", &one, &cents()), ["0.01", "0"]);
        assert_eq!(shares("0.01", &other, &cents()), ["0", "0.01"]);
    }

    #[test]
    fn a_weight_of_nothing_receives_nothing() {
        let given = weights(&[("a", "0"), ("b", "1"), ("c", "1"), ("d", "1")]);
        assert_eq!(shares("0.02", &given, &cents()), ["0", "0.01", "0.01", "0"]);
    }

    #[test]
    fn half_a_cent_is_reported_and_not_given_to_anyone() {
        let given = weights(&[("a", "1"), ("b", "1")]);
        let answer = allocate(&dollars("10.005"), &given, &cents(), &mut budget(100_000))
            .expect("shared out");
        assert_eq!(answer.shared().amount(), &dollars("10.00"));
        let left = answer.shared().residual();
        assert_eq!(
            (left.numerator(), left.denominator()),
            (&1.into(), &200.into())
        );
    }

    #[test]
    fn many_splits_add_back_and_no_share_is_a_whole_step_out() {
        let mut seed = 7_u64;
        let mut next = |below: u64| {
            seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
            (seed >> 33) % below
        };
        for step in ["0.01", "0.05", "1", "0.001"] {
            for _ in 0..100 {
                let text = format!("{}.{:02}", next(100_000_000), next(100));
                let given: Vec<(String, u64)> = (0..=next(9))
                    .map(|at| (format!("r{at}"), next(1_000) + 1))
                    .collect();
                let total: u64 = given.iter().map(|(_, weight)| weight).sum();
                let named = given
                    .iter()
                    .map(|(name, weight)| (name.clone(), Decimal::from_integer(*weight)));
                let weights = Weights::new(named.collect(), &mut budget(100_000)).expect("weights");
                // `allocate` adds the shares up itself and would have failed here
                let answer = allocate(
                    &dollars(&text),
                    &weights,
                    &steps(step),
                    &mut budget(10_000_000),
                )
                .expect("shared out");
                let step = Money::parse(step).expect("a step");
                let shared = answer.shared().amount().amount();
                for (share, (_, weight)) in answer.shares().iter().zip(&given) {
                    let due = shared.times(&Money::from_u64(*weight));
                    let got = share.amount.amount().times(&Money::from_u64(total));
                    let out = got.minus(&due).abs();
                    assert!(out.lt(&step.times(&Money::from_u64(total))), "{text}");
                }
            }
        }
    }

    #[test]
    fn a_very_long_amount_is_shared_to_the_cent_or_refused_for_cost() {
        let long = format!("{}.01", "9".repeat(60));
        let given = weights(&[("a", "1"), ("b", "2")]);
        let answer = shares(&long, &given, &cents());
        assert_eq!(answer[0], format!("{}.00", "3".repeat(60)));
        assert_eq!(answer[1], format!("{}.01", "6".repeat(60)));
        assert!(matches!(
            allocate(&dollars(&long), &given, &cents(), &mut budget(3)),
            Err(CommonError::Resource(_))
        ));
    }
}
