//! Trial balance reconciliation: debits and credits are compared currency by currency, and completeness and the links to
//! control accounts are checked on their own. Equal totals are not proof.

use std::collections::BTreeMap;

use vimbai_common::Money;

use super::TrialBalance;

#[derive(Debug, PartialEq, Eq)]
pub struct Reconciled {
    pub out_of_balance: Vec<(String, Money)>,
    pub complete: bool,
    pub control_differences: Vec<String>,
}

/// Check each currency nets to zero, the trial balance is complete, and each control account equals its sub-ledger.
pub fn reconcile(balance: &TrialBalance, subledgers: &BTreeMap<String, Money>) -> Reconciled {
    let mut by_currency: BTreeMap<String, Money> = BTreeMap::new();
    for ((_, currency), amount) in &balance.balances {
        let slot = by_currency
            .entry(currency.clone())
            .or_insert_with(Money::zero);
        *slot = slot.plus(amount);
    }
    let out_of_balance = by_currency
        .into_iter()
        .filter(|(_, net)| !net.is_zero())
        .collect();
    let control_differences = subledgers
        .iter()
        .filter(|(account, detail)| {
            balance
                .balances
                .iter()
                .find(|((held, _), _)| held == *account)
                .map(|(_, amount)| amount)
                != Some(detail)
        })
        .map(|(account, _)| account.clone())
        .collect();
    Reconciled {
        out_of_balance,
        complete: balance.complete,
        control_differences,
    }
}

#[cfg(test)]
mod tests {
    use super::super::{build, entry, Variant};
    use super::*;

    #[test]
    fn balanced_is_not_the_same_as_reconciled() {
        let balance = build(
            Variant::Unadjusted,
            "book-b",
            "2027-01-31",
            &[entry("je-1", "receivables", "revenue", "100")],
            |_| true,
            &["je-1", "je-2"],
        );
        let subledgers =
            BTreeMap::from([("receivables".to_string(), Money::parse("120").unwrap())]);
        let result = reconcile(&balance, &subledgers);
        assert!(result.out_of_balance.is_empty());
        assert!(!result.complete);
        assert_eq!(result.control_differences, vec!["receivables".to_string()]);
    }
}
