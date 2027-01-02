//! Public transfers: authorisation, conditions, posting, release and settlement observed on its own are separate evidence.
//! An authorisation with no settlement and no ledger receipt has applied nothing.

use vimbai_common::Money;

pub fn applied(authorised: &Money, settled: Option<&Money>, ledger_receipt: bool) -> Money {
    match (settled, ledger_receipt) {
        (Some(settled), true) => {
            if settled.minus(authorised).is_negative() {
                settled.clone()
            } else {
                authorised.clone()
            }
        }
        _ => Money::zero(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_authorisation_applies_nothing_alone() {
        let money = |text: &str| Money::parse(text).unwrap();
        assert_eq!(applied(&money("100"), None, false), Money::zero());
        assert_eq!(
            applied(&money("100"), Some(&money("70")), true),
            money("70")
        );
    }
}
