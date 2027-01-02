//! Conversion cost: taken from Costing's authorised allocation and the production that actually happened, not from the
//! inputs planned.

use vimbai_common::Money;

pub fn conversion(
    allocation_authorised: bool,
    actual_units: Option<&Money>,
    rate: &Money,
) -> Option<Money> {
    if !allocation_authorised {
        return None;
    }
    actual_units.map(|units| units.times(rate))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn planned_production_is_not_cost() {
        let money = |text: &str| Money::parse(text).unwrap();
        assert_eq!(conversion(true, None, &money("4")), None);
        assert_eq!(
            conversion(true, Some(&money("10")), &money("4")),
            Some(money("40"))
        );
        assert_eq!(conversion(false, Some(&money("10")), &money("4")), None);
    }
}
