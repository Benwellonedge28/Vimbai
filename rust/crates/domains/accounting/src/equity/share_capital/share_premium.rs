//! Share premium: the approved split between nominal capital and premium, traceable to real consideration.

use vimbai_common::Money;

pub fn split(
    units: &Money,
    nominal: &Money,
    consideration: &Money,
) -> Result<(Money, Money), String> {
    let capital = units.times(nominal);
    let premium = consideration.minus(&capital);
    if premium.is_negative() {
        return Err("The consideration is below nominal value.".into());
    }
    Ok((capital, premium))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nominal_and_premium_are_separate() {
        let money = |text: &str| Money::parse(text).unwrap();
        assert_eq!(
            split(&money("100"), &money("1"), &money("250")).unwrap(),
            (money("100"), money("150"))
        );
        assert!(split(&money("100"), &money("1"), &money("50")).is_err());
    }
}
