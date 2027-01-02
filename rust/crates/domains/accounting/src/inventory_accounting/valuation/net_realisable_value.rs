//! Net realisable value: the approved selling estimate less the costs to complete and to sell, on the policy's basis.

use vimbai_common::Money;

pub fn nrv(selling: Option<&Money>, to_complete: &Money, to_sell: &Money) -> Result<Money, String> {
    Ok(selling
        .ok_or("There is no approved selling estimate.")?
        .minus(to_complete)
        .minus(to_sell))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn costs_to_complete_and_sell_come_off() {
        let money = |text: &str| Money::parse(text).unwrap();
        assert_eq!(
            nrv(Some(&money("100")), &money("15"), &money("5")).unwrap(),
            money("80")
        );
        assert!(nrv(None, &money("15"), &money("5")).is_err());
    }
}
