//! Opening validation: each permanent opening balance, by account and currency, equals the qualified closing balance,
//! including zero balances and accounts mapped to a successor.

use std::collections::BTreeMap;

use vimbai_common::Money;

pub fn differences(
    closing: &BTreeMap<(String, String), Money>,
    opening: &BTreeMap<(String, String), Money>,
    successor: &BTreeMap<String, String>,
) -> Vec<String> {
    let mut found = Vec::new();
    for ((account, currency), amount) in closing {
        let target = successor.get(account).unwrap_or(account);
        let opened = opening
            .get(&(target.clone(), currency.clone()))
            .cloned()
            .unwrap_or_else(Money::zero);
        if &opened != amount {
            found.push(format!("{account} {currency}"));
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn openings_match_closings_through_successors() {
        let money = |text: &str| Money::parse(text).unwrap();
        let key = |account: &str| (account.to_string(), "USD".to_string());
        let closing = BTreeMap::from([
            (key("bank-old"), money("900")),
            (key("petty"), Money::zero()),
        ]);
        let opening = BTreeMap::from([(key("bank"), money("900"))]);
        let successor = BTreeMap::from([("bank-old".to_string(), "bank".to_string())]);
        assert!(differences(&closing, &opening, &successor).is_empty());
        assert_eq!(
            differences(&closing, &opening, &BTreeMap::new()),
            vec!["bank-old USD".to_string()]
        );
    }
}
