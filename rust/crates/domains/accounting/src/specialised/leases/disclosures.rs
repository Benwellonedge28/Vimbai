//! Lease disclosures: the maturity analysis and movements are reconciled to the asset and liability, and what does not
//! reconcile is flagged.

use vimbai_common::Money;

pub fn reconcile(maturities: &[Money], discount: &Money, liability: &Money) -> Result<(), Money> {
    let undiscounted = maturities
        .iter()
        .fold(Money::zero(), |sum, amount| sum.plus(amount));
    let difference = undiscounted.minus(discount).minus(liability);
    if difference.is_zero() {
        Ok(())
    } else {
        Err(difference)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_unreconciled_maturity_table_is_flagged() {
        let money = |text: &str| Money::parse(text).unwrap();
        assert!(reconcile(&[money("300"), money("300")], &money("50"), &money("550")).is_ok());
        assert_eq!(
            reconcile(&[money("300"), money("300")], &money("50"), &money("540")).unwrap_err(),
            money("10")
        );
    }
}
