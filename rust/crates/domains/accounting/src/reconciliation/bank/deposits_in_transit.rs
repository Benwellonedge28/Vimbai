//! Deposits in transit: a deposit in the ledger with no bank settlement yet at the same cut is a reconciling item. It is
//! not a new receipt.

pub fn in_transit<'a>(ledger_deposits: &[&'a str], settled_on_statement: &[&str]) -> Vec<&'a str> {
    ledger_deposits
        .iter()
        .filter(|deposit| !settled_on_statement.contains(deposit))
        .copied()
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_unsettled_deposit_reconciles_rather_than_posts() {
        assert_eq!(in_transit(&["dep-1", "dep-2"], &["dep-1"]), vec!["dep-2"]);
    }
}
