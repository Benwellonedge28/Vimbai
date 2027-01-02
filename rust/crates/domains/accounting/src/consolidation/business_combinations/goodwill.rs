//! Goodwill: consideration plus non-controlling interest less measured net assets, only when every input is measured.
//! It is never a plug to make an entry balance.

use vimbai_common::Money;

pub fn goodwill(
    consideration: &Money,
    noncontrolling: &Money,
    net_assets: &Money,
    unmeasured: &[&str],
) -> Result<Money, String> {
    if !unmeasured.is_empty() {
        return Err(format!(
            "Goodwill waits for {} to be measured.",
            unmeasured.join(", ")
        ));
    }
    Ok(consideration.plus(noncontrolling).minus(net_assets))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn goodwill_is_not_a_plug() {
        let money = |text: &str| Money::parse(text).unwrap();
        assert_eq!(
            goodwill(&money("1000"), &money("100"), &money("800"), &[]).unwrap(),
            money("300")
        );
        assert!(goodwill(&money("1000"), &money("100"), &money("800"), &["brand"]).is_err());
    }
}
