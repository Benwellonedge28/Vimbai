//! Cash reconciliation: opening cash plus the categorised flows must equal closing cash, all on the same cut and in the
//! same currency. A residual is shown, never absorbed.

use vimbai_common::Money;

pub fn residual(
    opening: &Money,
    flows: &[Money],
    closing: &Money,
    currencies: &[&str],
) -> Result<Money, String> {
    if currencies.windows(2).any(|pair| pair[0] != pair[1]) {
        return Err("The cash figures are in different currencies.".into());
    }
    let moved = flows.iter().fold(Money::zero(), |sum, flow| sum.plus(flow));
    Ok(closing.minus(&opening.plus(&moved)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_residual_is_shown() {
        let money = |text: &str| Money::parse(text).unwrap();
        assert_eq!(
            residual(
                &money("100"),
                &[money("30"), money("-10")],
                &money("120"),
                &["USD", "USD"]
            )
            .unwrap(),
            Money::zero()
        );
        assert_eq!(
            residual(&money("100"), &[money("30")], &money("125"), &["USD"]).unwrap(),
            money("-5")
        );
        assert!(residual(&money("1"), &[], &money("1"), &["USD", "EUR"]).is_err());
    }
}
