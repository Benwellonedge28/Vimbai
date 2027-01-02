//! Commitments: from accepted obligations, and only when the remaining authority covers them.

use vimbai_common::Money;

pub fn commit(
    remaining_authority: &Money,
    obligation: &Money,
    accepted: bool,
) -> Result<Money, String> {
    if !accepted {
        return Err("The obligation is not accepted.".into());
    }
    let left = remaining_authority.minus(obligation);
    if left.is_negative() {
        return Err("There is not enough authority left.".into());
    }
    Ok(left)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_commitment_needs_authority() {
        let money = |text: &str| Money::parse(text).unwrap();
        assert_eq!(
            commit(&money("50"), &money("30"), true).unwrap(),
            money("20")
        );
        assert!(commit(&money("50"), &money("60"), true).is_err());
    }
}
