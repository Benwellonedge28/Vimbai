//! Cash applied to receivables: only to invoices of the paying party, and never more than is open.

use vimbai_common::Money;

pub fn apply(
    open: &Money,
    amount: &Money,
    payer: &str,
    invoice_party: &str,
) -> Result<Money, String> {
    if payer != invoice_party {
        return Err("The payer is not the invoice's party.".into());
    }
    if open.minus(amount).is_negative() {
        return Err("More is applied than the invoice has open.".into());
    }
    Ok(open.minus(amount))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cash_applies_to_the_payers_own_invoice() {
        let money = |text: &str| Money::parse(text).unwrap();
        assert_eq!(
            apply(&money("100"), &money("30"), "acme", "acme").unwrap(),
            money("70")
        );
        assert!(apply(&money("100"), &money("30"), "zed", "acme").is_err());
    }
}
