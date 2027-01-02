//! Deferred tax: built from temporary differences, approved recoverability and evidence of the rate that will apply, not
//! by extending today's figures.

use vimbai_common::Money;

use super::temporary_differences::Difference;

pub fn deferred(
    difference: &Difference,
    future_rate: Option<&Money>,
    asset_recoverable: bool,
) -> Result<Money, String> {
    let rate = future_rate.ok_or("There is no evidence of the future rate.")?;
    match difference {
        Difference::Taxable(amount) => Ok(amount.times(rate).negate()),
        Difference::Deductible(amount) if asset_recoverable => Ok(amount.times(rate)),
        Difference::Deductible(_) => Ok(Money::zero()),
        Difference::None => Ok(Money::zero()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_unrecoverable_asset_is_not_recognised() {
        let money = |text: &str| Money::parse(text).unwrap();
        assert_eq!(
            deferred(
                &Difference::Taxable(money("200")),
                Some(&money("0.25")),
                true
            )
            .unwrap(),
            money("-50")
        );
        assert_eq!(
            deferred(
                &Difference::Deductible(money("100")),
                Some(&money("0.25")),
                false
            )
            .unwrap(),
            Money::zero()
        );
        assert!(deferred(&Difference::None, None, true).is_err());
    }
}
