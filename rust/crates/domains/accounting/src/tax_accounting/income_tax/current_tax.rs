//! Current tax: needs the exact accepted policy inputs and the approved treatment. Calculating it is not the same as the
//! authority accepting a return.

use vimbai_common::Money;

pub fn current(taxable_profit: Option<&Money>, rate: Option<&Money>) -> Result<Money, String> {
    match (taxable_profit, rate) {
        (Some(profit), Some(rate)) => Ok(profit.max_zero().times(rate).round_half_up(2)),
        _ => Err("Current tax needs the accepted taxable profit and rate.".into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn current_tax_needs_its_inputs() {
        let money = |text: &str| Money::parse(text).unwrap();
        assert_eq!(
            current(Some(&money("1000")), Some(&money("0.25"))).unwrap(),
            money("250")
        );
        assert!(current(None, Some(&money("0.25"))).is_err());
    }
}
