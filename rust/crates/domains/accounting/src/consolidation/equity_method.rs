//! The equity method: the investor's share of the investee's result, from applicable evidence, an approved basis and an
//! effective date. The investment's ownership records are not duplicated here.

use vimbai_common::Money;

pub fn share_of_result(
    investee_result: &Money,
    ownership: &Money,
    basis_approved: bool,
) -> Result<Money, String> {
    if !basis_approved {
        return Err("The equity method basis has not been approved.".into());
    }
    Ok(investee_result.times(ownership).round_half_up(6))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_share_follows_ownership() {
        assert_eq!(
            share_of_result(
                &Money::parse("500").unwrap(),
                &Money::parse("0.3").unwrap(),
                true
            )
            .unwrap(),
            Money::parse("150").unwrap()
        );
        assert!(share_of_result(
            &Money::parse("500").unwrap(),
            &Money::parse("0.3").unwrap(),
            false
        )
        .is_err());
    }
}
