//! Realised exchange difference: the functional value of the consideration for the settled part, less that part's
//! carrying amount. For an asset a higher consideration is a gain; for a liability it is a loss. A change already
//! remeasured is in the carrying amount, so it is not counted again.

use vimbai_common::Money;

pub fn realised(consideration: &Money, carrying_portion: &Money, is_asset: bool) -> Money {
    let difference = consideration.minus(carrying_portion);
    if is_asset {
        difference
    } else {
        difference.negate()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_sign_follows_asset_or_liability() {
        let money = |text: &str| Money::parse(text).unwrap();
        assert_eq!(realised(&money("48"), &money("44"), true), money("4"));
        assert_eq!(realised(&money("48"), &money("44"), false), money("-4"));
    }
}
