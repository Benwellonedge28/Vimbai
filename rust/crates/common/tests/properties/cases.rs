//! What holds for any values. The values come from a fixed start, so that a failure can be repeated.

use vimbai_common::errors::CommonError;
use vimbai_common::monetary::allocation::{allocate, Weights};
use vimbai_common::monetary::arithmetic::sum;
use vimbai_common::monetary::representation::{CurrencyAmount, CurrencyId};
use vimbai_common::numeric::decimal::{add_decimal, Decimal};
use vimbai_common::numeric::precision::Scale;
use vimbai_common::numeric::rounding::{QuantizationPolicy, RoundingMode};

use super::{budget, written, Answer, Case};

/// SplitMix64, which is published and the same everywhere.
struct Numbers(u64);

impl Numbers {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mixed = (self.0 ^ (self.0 >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        let mixed = (mixed ^ (mixed >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        mixed ^ (mixed >> 31)
    }

    /// Up to nineteen digits either side of zero, with up to twelve places.
    fn decimal(&mut self) -> Decimal {
        let places = Scale::new((self.next() % 13) as i32);
        Decimal::from_parts((self.next() as i64).into(), places)
    }
}

pub fn run(case: &Case) -> Option<Answer> {
    let check: fn(&mut Numbers) -> Result<bool, CommonError> = match case.operation.as_str() {
        "adding_in_any_order" => any_order,
        "sharing_keeps_the_total" => keeps_the_total,
        _ => return None,
    };
    let mut numbers = Numbers(case.number("start"));
    for round in 0..case.number::<u32>("rounds") {
        match check(&mut numbers) {
            Ok(true) => {}
            Ok(false) => return Some(Ok(format!("fails in round {round}"))),
            Err(error) => return Some(Err(error)),
        }
    }
    Some(Ok("holds".to_string()))
}

fn any_order(numbers: &mut Numbers) -> Result<bool, CommonError> {
    let budget = &mut budget();
    let (a, b, c) = (numbers.decimal(), numbers.decimal(), numbers.decimal());
    let left = add_decimal(&add_decimal(&a, &b, budget)?, &c, budget)?;
    let right = add_decimal(&a, &add_decimal(&c, &b, budget)?, budget)?;
    Ok(written(&left)? == written(&right)?)
}

fn keeps_the_total(numbers: &mut Numbers) -> Result<bool, CommonError> {
    let budget = &mut budget();
    let usd = CurrencyId::new("USD")?;
    let amount = CurrencyAmount::new(numbers.decimal().into_money(), usd.clone());
    let recipients = numbers.next() % 20 + 1;
    let weights = (0..recipients).map(|number| {
        let weight = numbers.next() % 1000 + 1;
        (format!("r{number}"), Decimal::from_integer(weight))
    });
    let weights = Weights::new(weights.collect(), budget)?;
    let policy = QuantizationPolicy::to_places(Scale::new(2), RoundingMode::HalfEven);
    let allocation = allocate(&amount, &weights, &policy, budget)?;
    let shares = allocation.shares().iter().map(|share| &share.amount);
    Ok(sum(&usd, shares, budget)? == *allocation.shared().amount())
}
