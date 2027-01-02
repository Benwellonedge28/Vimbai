//! Investing flows: verified cash paid or received for long-term assets. Recognising an asset is not a cash flow; an
//! asset bought on credit has none until it is paid.

use vimbai_common::Money;

pub fn investing(asset_recognised: &Money, cash_paid_verified: Option<&Money>) -> Money {
    let _ = asset_recognised;
    cash_paid_verified
        .map(Money::negate)
        .unwrap_or_else(Money::zero)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_asset_on_credit_has_no_investing_flow_yet() {
        let machine = Money::parse("5000").unwrap();
        assert_eq!(investing(&machine, None), Money::zero());
        assert_eq!(
            investing(&machine, Some(&Money::parse("2000").unwrap())),
            Money::parse("-2000").unwrap()
        );
    }
}
