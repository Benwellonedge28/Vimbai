//! A restore's report: what is missing, doubled, different, or out of order. Restored is not verified, and verified is not switched to.

use std::collections::BTreeSet;

use crate::journal_read::journal_reader::Journal;
use crate::recovery_verification::{
    divergence, duplicate_records, missing_records, restored_accounts, restored_balances,
    restored_history,
};

#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct RecoveryReport {
    pub missing: Vec<String>,
    pub extra: Vec<String>,
    pub duplicated: Vec<String>,
    pub differing: Vec<String>,
    pub accounts_missing: Vec<String>,
    pub balances_differing: Vec<(String, String)>,
    pub order_kept: bool,
}

impl RecoveryReport {
    pub fn matches(&self) -> bool {
        self.missing.is_empty()
            && self.extra.is_empty()
            && self.duplicated.is_empty()
            && self.differing.is_empty()
            && self.accounts_missing.is_empty()
            && self.balances_differing.is_empty()
            && self.order_kept
    }
}

pub fn compare(
    source: &Journal,
    restored: &Journal,
    source_chart: &BTreeSet<String>,
    restored_chart: &BTreeSet<String>,
) -> RecoveryReport {
    RecoveryReport {
        missing: missing_records::missing(source, restored),
        extra: missing_records::missing(restored, source),
        duplicated: duplicate_records::duplicated(restored),
        differing: divergence::differing(source, restored),
        accounts_missing: restored_accounts::missing(source_chart, restored_chart),
        balances_differing: restored_balances::differing(source, restored),
        order_kept: restored_history::same_order(source, restored),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::journal_read::journal_reader::from_rows;
    use serde_json::json;

    fn entry(id: &str, amount: &str) -> serde_json::Value {
        json!({"id": id, "status": "posted", "created_at": id, "lines": [
            {"account_number": "1000", "debit": amount, "credit": "0"},
            {"account_number": "4000", "debit": "0", "credit": amount}]})
    }

    #[test]
    fn a_copy_missing_one_entry_and_changing_another_is_not_ready() {
        let source =
            from_rows("b", &[entry("e1", "5"), entry("e2", "7"), entry("e3", "9")]).unwrap();
        let same = from_rows("b", &[entry("e1", "5"), entry("e2", "7"), entry("e3", "9")]).unwrap();
        let chart: BTreeSet<String> = ["1000".to_owned(), "4000".to_owned()].into();
        assert!(compare(&source, &same, &chart, &chart).matches());
        let broken = from_rows("b", &[entry("e1", "5"), entry("e2", "8")]).unwrap();
        let report = compare(&source, &broken, &chart, &chart);
        assert_eq!(report.missing, vec!["e3".to_owned()]);
        assert_eq!(report.differing, vec!["e2".to_owned()]);
        assert!(!report.balances_differing.is_empty());
        assert!(!report.matches());
    }
}
