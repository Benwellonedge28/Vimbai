//! Encumbrances: only the supported reserved portion is released, on acceptance, cancellation or a successor commitment.
//! Nothing is charged twice.

use vimbai_common::Money;

pub fn release(reserved: &Money, supported: &Money) -> (Money, Money) {
    let released = if supported.minus(reserved).is_negative() {
        supported.clone()
    } else {
        reserved.clone()
    };
    (released.clone(), reserved.minus(&released))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn release_never_exceeds_the_reservation() {
        let money = |text: &str| Money::parse(text).unwrap();
        assert_eq!(
            release(&money("100"), &money("60")),
            (money("60"), money("40"))
        );
        assert_eq!(
            release(&money("100"), &money("150")),
            (money("100"), Money::zero())
        );
    }
}
