//! Acquisition cost: the accepted quantity and the eligible purchase charges, in one currency and basis. Goods ordered or
//! rejected do not count.

use vimbai_common::Money;

pub fn cost(accepted_units: &Money, unit_price: &Money, eligible_charges: &Money) -> Money {
    accepted_units.times(unit_price).plus(eligible_charges)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_accepted_units_are_costed() {
        let money = |text: &str| Money::parse(text).unwrap();
        assert_eq!(cost(&money("2"), &money("10"), &Money::zero()), money("20"));
        assert_eq!(cost(&money("2"), &money("10"), &money("3")), money("23"));
    }
}
