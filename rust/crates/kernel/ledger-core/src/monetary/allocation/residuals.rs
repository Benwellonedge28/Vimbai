//! What is left when a whole is split: the whole minus the parts, kept and stated. It is never dropped or added to a part without saying.

use vimbai_common::Money;

pub fn residual(whole: &Money, parts: &[Money]) -> Money {
    whole.minus(&Money::sum(parts.iter()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_hundred_split_in_three_by_cents_leaves_one_cent_to_state() {
        let third = Money::parse("33.33").unwrap();
        let left = residual(
            &Money::parse("100").unwrap(),
            &[third.clone(), third.clone(), third],
        );
        assert_eq!(left, Money::parse("0.01").unwrap());
    }
}
