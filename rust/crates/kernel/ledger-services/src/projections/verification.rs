//! A projection is checked against the journal it came from: the same balances, account by account.

use std::collections::BTreeMap;

use vimbai_common::Money;

use crate::journal_read::journal_reader::Journal;
use crate::projections::balance_projection::balances;
use crate::projections::discrepancy::differences;

pub fn agrees(
    kept: &BTreeMap<(String, String), Money>,
    journal: &Journal,
) -> Vec<(String, String)> {
    differences(kept, &balances(journal))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::journal_read::journal_reader::from_rows;
    use serde_json::json;

    #[test]
    fn a_kept_balance_that_drifted_is_named() {
        let rows = [
            json!({"id": "e", "status": "posted", "lines": [{"account_number": "1000", "debit": "5", "credit": "0"}, {"account_number": "4000", "debit": "0", "credit": "5"}]}),
        ];
        let journal = from_rows("b", &rows).unwrap();
        let mut kept = balances(&journal);
        assert!(agrees(&kept, &journal).is_empty());
        kept.insert(("1000".into(), String::new()), Money::parse("6").unwrap());
        assert_eq!(
            agrees(&kept, &journal),
            vec![("1000".to_owned(), String::new())]
        );
    }
}
