//! A trial balance is verified in each currency over the whole Book, by the ledger kernel. Equal grand totals across currencies prove
//! nothing; every currency has to balance on its own.

use crate::trial_balance::completeness::Cover;
use crate::trial_balance::result::TrialBalanceResult;

pub fn problems(found: &TrialBalanceResult) -> Vec<String> {
    let mut said = Vec::new();
    if found.cover == Cover::Part {
        said.push("a part of a Book is not judged".to_owned());
    }
    for (currency, amount) in crate::trial_balance::discrepancy::out_by(&found.verdict) {
        let name = if currency.is_empty() {
            "the Book's currency".to_owned()
        } else {
            currency
        };
        said.push(format!("out by {} in {name}", amount.to_every_place()));
    }
    said
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::journal_read::journal_reader::from_rows;
    use crate::ledger_read::Window;
    use crate::trial_balance::builder::build;
    use crate::trial_balance::request::{Kind, TrialBalanceRequest};
    use serde_json::json;
    use std::collections::BTreeSet;

    #[test]
    fn two_currencies_out_by_opposite_amounts_are_each_named() {
        let rows = [
            json!({"id": "x", "status": "posted", "entry_date": "2026-01-01", "created_at": "1",
            "lines": [{"account_number": "1", "debit": "5", "credit": "0", "currency": "USD"},
                      {"account_number": "2", "debit": "0", "credit": "5", "currency": "ZAR"}]}),
        ];
        let journal = from_rows("b", &rows).unwrap();
        let found = build(
            &journal,
            &TrialBalanceRequest {
                kind: Kind::Closing,
                window: Window::default(),
                accounts: None,
            },
            &BTreeSet::new(),
        );
        let said = problems(&found);
        assert_eq!(said.len(), 2, "{said:?}");
    }
}
