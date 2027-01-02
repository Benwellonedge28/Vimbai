//! Recognising suspense: an authorised suspense account and a qualifying unresolved amount. An uncertain amount with no
//! accounting basis creates no posting, and nothing claims to be posted without a receipt.

use vimbai_common::Money;

pub fn postable(amount: Option<&Money>, account_authorised: bool, basis: Option<&str>) -> bool {
    amount.is_some() && account_authorised && basis.is_some()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_unknown_amount_is_not_posted() {
        let ten = Money::parse("10").unwrap();
        assert!(!postable(None, true, Some("receipt unidentified")));
        assert!(!postable(Some(&ten), true, None));
        assert!(postable(Some(&ten), true, Some("receipt unidentified")));
    }
}
