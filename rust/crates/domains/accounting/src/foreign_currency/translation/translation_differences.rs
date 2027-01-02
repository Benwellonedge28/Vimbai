//! Translation differences: computed from a coherent group cut and routed under policy. A translation difference is never
//! cash.

use vimbai_common::Money;

pub fn difference(
    closing_translated_net: &Money,
    opening_translated_net: &Money,
    translated_result: &Money,
) -> Money {
    closing_translated_net
        .minus(opening_translated_net)
        .minus(translated_result)
}

pub fn is_cash_flow() -> bool {
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_difference_is_not_cash() {
        let money = |text: &str| Money::parse(text).unwrap();
        assert_eq!(
            difference(&money("144"), &money("100"), &money("22")),
            money("22")
        );
        assert!(!is_cash_flow());
    }
}
