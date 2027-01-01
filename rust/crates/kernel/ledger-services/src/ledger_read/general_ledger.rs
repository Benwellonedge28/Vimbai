//! Every account's ledger over one window, from one read of the journal. Only a complete read gives totals a trial balance may use.

use std::collections::BTreeSet;

use crate::journal_read::journal_reader::Journal;
use crate::ledger_read::account_ledger::{ledger, AccountLedger};
use crate::ledger_read::ledger_window::Window;

pub fn general(
    journal: &Journal,
    window: &Window,
    debit_normal: impl Fn(&str) -> bool,
) -> Vec<AccountLedger> {
    let accounts: BTreeSet<&str> = journal
        .posted
        .iter()
        .flat_map(|entry| entry.lines.iter().map(|line| line.account.as_str()))
        .collect();
    accounts
        .into_iter()
        .map(|account| ledger(journal, account, debit_normal(account), window))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::journal_read::journal_reader::from_rows;
    use serde_json::json;
    use vimbai_common::Money;

    #[test]
    fn every_account_closes_and_the_debit_and_credit_sides_net_to_nothing() {
        let rows = [
            json!({"id": "a", "status": "posted", "entry_date": "2026-01-05", "created_at": "1",
            "lines": [{"account_number": "1000", "debit": "40", "credit": "0"}, {"account_number": "4000", "debit": "0", "credit": "40"}]}),
        ];
        let journal = from_rows("b", &rows).unwrap();
        let all = general(&journal, &Window::default(), |account| {
            account.starts_with('1')
        });
        assert_eq!(all.len(), 2);
        let net = all.iter().fold(Money::zero(), |total, one| {
            let closing = one.closing.clone().unwrap();
            if one.account.starts_with('1') {
                total.plus(&closing)
            } else {
                total.minus(&closing)
            }
        });
        assert!(net.is_zero());
    }
}
