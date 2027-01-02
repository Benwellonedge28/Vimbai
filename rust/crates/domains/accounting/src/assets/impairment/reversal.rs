//! Reversing an impairment: capped at what the carrying amount would have been with no impairment. A class the policy
//! forbids reversing cannot be reversed.

use vimbai_common::Money;

pub fn reversal(
    carrying: &Money,
    recoverable: &Money,
    would_have_been: &Money,
    class_reversible: bool,
) -> Result<Money, String> {
    if !class_reversible {
        return Err("This class of asset cannot have an impairment reversed.".into());
    }
    let ceiling = if recoverable.minus(would_have_been).is_negative() {
        recoverable
    } else {
        would_have_been
    };
    Ok(ceiling.minus(carrying).max_zero())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_reversal_stops_at_the_unimpaired_amount() {
        let money = |text: &str| Money::parse(text).unwrap();
        assert_eq!(
            reversal(&money("60"), &money("100"), &money("80"), true).unwrap(),
            money("20")
        );
        assert!(reversal(&money("60"), &money("100"), &money("80"), false).is_err());
    }
}
