//! Useful life: an approved, effective-dated estimate. A change spreads what is left over the remaining life from then on,
//! without touching charges already posted.

use vimbai_common::Money;

pub fn remaining_charge(
    carrying: &Money,
    residual: &Money,
    remaining_periods: u32,
) -> Result<Money, String> {
    if remaining_periods == 0 {
        return Err("No periods remain.".into());
    }
    Ok(carrying
        .minus(residual)
        .over(&Money::from_i64(i64::from(remaining_periods)))
        .round_half_up(2))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_longer_life_lowers_future_charges() {
        let money = |text: &str| Money::parse(text).unwrap();
        assert_eq!(
            remaining_charge(&money("80"), &money("20"), 6).unwrap(),
            money("10")
        );
        assert_eq!(
            remaining_charge(&money("80"), &money("20"), 12).unwrap(),
            money("5")
        );
    }
}
