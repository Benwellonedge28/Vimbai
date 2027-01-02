//! Borrowing costs: the part that may be capitalised is split from ordinary finance expense under the configured policy.
//! Nothing here takes out a loan or publishes a rate.

pub mod capitalisation;
pub mod expense_recognition;

use vimbai_common::Money;

pub fn split(total: &Money, eligible: &Money) -> Result<(Money, Money), String> {
    if total.minus(eligible).is_negative() {
        return Err("More is marked eligible than was incurred.".into());
    }
    Ok((eligible.clone(), total.minus(eligible)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn eligible_and_ordinary_cost_add_up() {
        let money = |text: &str| Money::parse(text).unwrap();
        assert_eq!(
            split(&money("100"), &money("60")).unwrap(),
            (money("60"), money("40"))
        );
        assert!(split(&money("100"), &money("120")).is_err());
    }
}
