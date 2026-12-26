#![forbid(unsafe_code)]

//! Sharing an amount out.

mod timing;

use timing::{conditions, time};
use vimbai_common::monetary::allocation::{allocate, Weights};
use vimbai_common::monetary::arithmetic::sum;
use vimbai_common::monetary::representation::{CurrencyAmount, CurrencyId};
use vimbai_common::numeric::precision::Scale;
use vimbai_common::numeric::rounding::{QuantizationPolicy, RoundingMode};
use vimbai_common::Money;

fn main() {
    conditions("sharing an amount out evenly and adding the shares up again");
    let usd = CurrencyId::new("USD").expect("a currency");
    let policy = QuantizationPolicy::to_places(Scale::new(2), RoundingMode::HalfEven);
    for (amount, size) in [("0.05", 3), ("1000000.01", 1_000), ("1000000.01", 10_000)] {
        let amount = Money::parse(amount).expect("an amount");
        let amount = CurrencyAmount::new(amount, usd.clone());
        let names: Vec<String> = (0..size).map(|number| format!("r{number}")).collect();
        time("allocate", size, &amount, |budget| {
            let weights = Weights::even(names.clone(), budget)?;
            let allocation = allocate(&amount, &weights, &policy, budget)?;
            sum(
                &usd,
                allocation.shares().iter().map(|share| &share.amount),
                budget,
            )
        });
    }
}
