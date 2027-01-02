//! Reducing balance: the approved rate times the opening carrying amount, capped at what is left to depreciate.

use vimbai_common::Money;

pub fn charge(opening_carrying: &Money, residual: &Money, rate: &Money) -> Money {
    let remaining = opening_carrying.minus(residual).max_zero();
    let charge = opening_carrying.times(rate).round_half_up(2);
    if remaining.minus(&charge).is_negative() {
        remaining
    } else {
        charge
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_charge_stops_at_the_residual() {
        let money = |text: &str| Money::parse(text).unwrap();
        assert_eq!(
            charge(&money("1000"), &money("100"), &money("0.25")),
            money("250")
        );
        assert_eq!(
            charge(&money("120"), &money("100"), &money("0.25")),
            money("20")
        );
    }
}
