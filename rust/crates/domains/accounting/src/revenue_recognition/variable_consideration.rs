//! Variable consideration: the estimate, its basis, the constraint and its approval version are kept apart from cash
//! actually received and from the final entitlement.

use vimbai_common::Money;

pub fn constrained(estimate: &Money, highly_probable_no_reversal: &Money) -> Money {
    if estimate.minus(highly_probable_no_reversal).is_negative() {
        estimate.clone()
    } else {
        highly_probable_no_reversal.clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_constraint_caps_the_estimate() {
        let money = |text: &str| Money::parse(text).unwrap();
        assert_eq!(constrained(&money("200"), &money("150")), money("150"));
        assert_eq!(constrained(&money("100"), &money("150")), money("100"));
    }
}
