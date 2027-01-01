//! The difference found when reconciling: a signed exact amount when the two sides can be compared, or the reason they cannot. Finding it
//! writes nothing and settles nothing.

use vimbai_common::Money;

#[derive(Debug, PartialEq, Eq)]
pub enum Difference {
    Amount(Money),
    NotComparable(&'static str),
}

pub fn difference(
    ours: &Money,
    ours_currency: &str,
    theirs: &Money,
    theirs_currency: &str,
) -> Difference {
    if ours_currency != theirs_currency {
        return Difference::NotComparable("the two sides are in different currencies");
    }
    Difference::Amount(theirs.minus(ours))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_difference_is_exact_and_two_currencies_are_not_compared() {
        let m = |text: &str| Money::parse(text).unwrap();
        assert_eq!(
            difference(&m("100"), "USD", &m("99.5"), "USD"),
            Difference::Amount(m("-0.5"))
        );
        assert!(matches!(
            difference(&m("100"), "USD", &m("100"), "EUR"),
            Difference::NotComparable(_)
        ));
    }
}
