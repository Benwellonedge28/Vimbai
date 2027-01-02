//! Allocating a prepayment: the approved cost is split over the stated benefit basis, and the rounding residual is placed
//! by the currency's rounding policy so the slices add back exactly to the cost.

use vimbai_common::Money;

pub fn slices(cost: &Money, count: i64, places: i64) -> Vec<Money> {
    if count <= 0 {
        return Vec::new();
    }
    let each = cost.over(&Money::from_i64(count)).round_half_up(places);
    let mut out: Vec<Money> = (0..count - 1).map(|_| each.clone()).collect();
    let used = out.iter().fold(Money::zero(), |sum, slice| sum.plus(slice));
    out.push(cost.minus(&used));
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slices_add_back_exactly() {
        let money = |text: &str| Money::parse(text).unwrap();
        let out = slices(&money("100"), 3, 2);
        assert_eq!(out, vec![money("33.33"), money("33.33"), money("33.34")]);
    }
}
