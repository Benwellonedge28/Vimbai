//! Residual value, kept by revision and currency. When the carrying amount reaches the residual, the charge is zero; the
//! asset is not retired because of it.

use vimbai_common::Money;

pub fn charge(carrying: &Money, residual: &Money, scheduled: &Money) -> Money {
    let room = carrying.minus(residual).max_zero();
    if room.minus(scheduled).is_negative() {
        room
    } else {
        scheduled.clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn at_the_residual_the_charge_is_zero() {
        let money = |text: &str| Money::parse(text).unwrap();
        assert_eq!(
            charge(&money("20"), &money("20"), &money("10")),
            Money::zero()
        );
        assert_eq!(charge(&money("25"), &money("20"), &money("10")), money("5"));
    }
}
