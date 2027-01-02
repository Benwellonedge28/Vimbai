//! Derecognising an instrument: needs an accepted expiry or transfer, with any continuing involvement stated and the
//! part of the measurement it affects.

use vimbai_common::Money;

pub fn derecognise(
    carrying: &Money,
    transferred_share: &Money,
    continuing_involvement: Option<&Money>,
) -> Result<(Money, Money), String> {
    let removed = carrying.times(transferred_share);
    let kept = carrying
        .minus(&removed)
        .plus(continuing_involvement.unwrap_or(&Money::zero()));
    if removed.is_negative() || carrying.minus(&removed).is_negative() {
        return Err("The share transferred is not between nothing and all.".into());
    }
    Ok((removed, kept))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn continuing_involvement_stays_on_the_books() {
        let money = |text: &str| Money::parse(text).unwrap();
        assert_eq!(
            derecognise(&money("1000"), &money("0.8"), Some(&money("50"))).unwrap(),
            (money("800"), money("250"))
        );
    }
}
