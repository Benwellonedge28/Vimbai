//! Gain or loss on disposal: supported net proceeds less the carrying amount at disposal. Consideration that is not
//! verified is kept apart; it is not zero proceeds.

use vimbai_common::Money;

pub fn gain_or_loss(net_proceeds: Option<&Money>, carrying: &Money) -> Result<Money, String> {
    net_proceeds
        .map(|proceeds| proceeds.minus(carrying))
        .ok_or_else(|| "The proceeds are not verified, so the result is not known.".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unverified_proceeds_are_not_zero() {
        let money = |text: &str| Money::parse(text).unwrap();
        assert!(gain_or_loss(None, &money("20")).is_err());
        assert_eq!(
            gain_or_loss(Some(&Money::zero()), &money("20")).unwrap(),
            money("-20")
        );
        assert_eq!(
            gain_or_loss(Some(&money("35")), &money("20")).unwrap(),
            money("15")
        );
    }
}
