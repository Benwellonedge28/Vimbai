//! A reversal intent: the candidate inverse of the original, under the ledger's rule that a whole entry is reversed
//! exactly once. Whether it posted is read from its receipt separately.

use std::collections::BTreeSet;

use vimbai_common::Money;

pub fn reverse(
    reversed: &BTreeSet<String>,
    original: &str,
    lines: &[(String, Money)],
) -> Result<Vec<(String, Money)>, String> {
    if reversed.contains(original) {
        return Err(format!("{original} has already been reversed."));
    }
    Ok(lines
        .iter()
        .map(|(account, amount)| (account.clone(), amount.negate()))
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_reversal_inverts_every_line_once() {
        let money = |text: &str| Money::parse(text).unwrap();
        let lines = vec![
            ("receivable".to_string(), money("120")),
            ("revenue".to_string(), money("-120")),
        ];
        assert_eq!(
            reverse(&BTreeSet::new(), "je-1", &lines).unwrap()[0].1,
            money("-120")
        );
        assert!(reverse(&BTreeSet::from(["je-1".to_string()]), "je-1", &lines).is_err());
    }
}
