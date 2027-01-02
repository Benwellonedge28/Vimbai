//! Input tax: needs recoverability evidence validated on its own. A tax label on an invoice is not that evidence.

use vimbai_common::Money;

pub fn claimable(
    invoice_tax: &Money,
    validated_recoverable_share: Option<&Money>,
) -> Option<Money> {
    validated_recoverable_share.map(|share| invoice_tax.times(share).round_half_up(2))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_invoice_label_alone_claims_nothing() {
        let money = |text: &str| Money::parse(text).unwrap();
        assert_eq!(claimable(&money("15"), None), None);
        assert_eq!(
            claimable(&money("15"), Some(&money("0.6"))),
            Some(money("9"))
        );
    }
}
