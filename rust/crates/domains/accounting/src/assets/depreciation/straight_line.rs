//! Straight-line depreciation: the exact depreciable basis (cost less residual) spread evenly over the eligible periods,
//! with the rounding difference settled in the final period.

use vimbai_common::Money;

pub fn schedule(cost: &Money, residual: &Money, periods: u32, places: i64) -> Vec<Money> {
    let basis = cost.minus(residual);
    if periods == 0 {
        return vec![];
    }
    let each = basis
        .over(&Money::from_i64(i64::from(periods)))
        .round_half_up(places);
    let mut left = basis;
    let mut charges = Vec::new();
    for index in 0..periods {
        let charge = if index + 1 == periods {
            left.clone()
        } else {
            each.clone()
        };
        left = left.minus(&charge);
        charges.push(charge);
    }
    charges
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_final_period_takes_the_rounding() {
        let money = |text: &str| Money::parse(text).unwrap();
        let charges = schedule(&money("100"), &money("0"), 3, 2);
        assert_eq!(
            charges,
            vec![money("33.33"), money("33.33"), money("33.34")]
        );
    }
}
