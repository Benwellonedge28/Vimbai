//! Ownership contributions: need authoritative contribution facts and evidence. An ownership percentage alone says nothing
//! about capital paid in.

use vimbai_common::Money;

pub fn paid_in(evidenced_contributions: &[Money], _ownership_percentage: Option<&Money>) -> Money {
    evidenced_contributions
        .iter()
        .fold(Money::zero(), |sum, amount| sum.plus(amount))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_percentage_is_not_capital() {
        assert_eq!(
            paid_in(&[], Some(&Money::parse("0.5").unwrap())),
            Money::zero()
        );
        assert_eq!(
            paid_in(&[Money::parse("500").unwrap()], None),
            Money::parse("500").unwrap()
        );
    }
}
