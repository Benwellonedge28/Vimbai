//! How an amount is held: Common's exact Money, with its sign and every decimal digit, and never a binary fraction.

use vimbai_common::Money;

/// The amount written with every digit it has, sign included.
pub fn every_digit(amount: &Money) -> String {
    amount.to_every_place()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_tenth_is_held_exactly_and_three_tenths_make_exactly_point_three() {
        let tenth = Money::parse("0.1").unwrap();
        let three = tenth.plus(&tenth).plus(&tenth);
        assert_eq!(three, Money::parse("0.3").unwrap());
        assert_eq!(
            every_digit(&Money::parse("-12.345678901").unwrap()),
            "-12.345678901"
        );
    }
}
