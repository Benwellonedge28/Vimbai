//! Parts that add back to the whole.

use vimbai_common::errors::CommonError;
use vimbai_common::monetary::allocation::{allocate, Weights};
use vimbai_common::monetary::representation::{CurrencyAmount, CurrencyId};
use vimbai_common::numeric::decimal::{parse_decimal, Decimal};
use vimbai_common::numeric::precision::Scale;
use vimbai_common::numeric::rounding::{QuantizationPolicy, RoundingMode};
use vimbai_common::Money;

use super::{budget, written, Answer, Case};

pub fn run(case: &Case) -> Option<Answer> {
    let budget = &mut budget();
    match case.operation.as_str() {
        "by_weight" => {
            let weights = case.list("weights").into_iter().map(|entry| {
                let (name, weight) = entry.split_once('=').expect("name=weight");
                Ok((name.to_string(), parse_decimal(weight, budget)?))
            });
            let weights: Result<Vec<(String, Decimal)>, CommonError> = weights.collect();
            Some(weights.and_then(|weights| share(case, Weights::new(weights, budget)?)))
        }
        "evenly" => {
            let names = case.list("names").into_iter().map(str::to_string);
            Some(Weights::even(names.collect(), budget).and_then(|weights| share(case, weights)))
        }
        _ => None,
    }
}

/// The parts in the order given, then the total they were made from.
fn share(case: &Case, weights: Weights) -> Answer {
    let policy =
        QuantizationPolicy::to_places(Scale::new(case.number("places")), RoundingMode::HalfEven);
    let amount: Money = case.decimal("amount")?.into_money();
    let amount = CurrencyAmount::new(amount, CurrencyId::new("USD")?);
    let allocation = allocate(&amount, &weights, &policy, &mut budget())?;
    let shares = allocation.shares().iter().map(|share| {
        let amount = written(&Decimal::from_money(share.amount.amount())?)?;
        Ok(format!("{}={amount}", share.recipient))
    });
    let shares: Result<Vec<_>, CommonError> = shares.collect();
    let total = written(&Decimal::from_money(allocation.shared().amount().amount())?)?;
    Ok(format!("{} of {total}", shares?.join(" ")))
}
