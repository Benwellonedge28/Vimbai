//! Cash equivalents: decided by Accounting's versioned classification, not by the bank account's type or a convenient
//! label.

use std::collections::BTreeMap;

pub fn is_cash_equivalent(
    classification: &BTreeMap<&str, bool>,
    account: &str,
    _bank_label: &str,
) -> Option<bool> {
    classification.get(account).copied()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_label_does_not_decide() {
        let classification = BTreeMap::from([("deposit-90-days", false)]);
        assert_eq!(
            is_cash_equivalent(&classification, "deposit-90-days", "cash"),
            Some(false)
        );
        assert_eq!(is_cash_equivalent(&classification, "unknown", "cash"), None);
    }
}
