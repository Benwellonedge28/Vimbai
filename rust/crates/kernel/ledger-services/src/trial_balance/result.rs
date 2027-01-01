//! A trial balance: its rows, its column totals in each currency, whether it covers the whole Book, and the kernel's verdict. A part of a
//! Book has no verdict.

use std::collections::BTreeMap;

use vimbai_common::Money;
use vimbai_ledger_core::balance_integrity::trial_balance_constraints::TrialBalance as Verdict;

use crate::trial_balance::account_rows::Row;
use crate::trial_balance::completeness::Cover;

#[derive(Debug, PartialEq, Eq)]
pub struct TrialBalanceResult {
    pub rows: Vec<Row>,
    pub totals: BTreeMap<String, (Money, Money)>,
    pub cover: Cover,
    pub verdict: Verdict,
}

impl TrialBalanceResult {
    pub fn balances(&self) -> bool {
        self.verdict == Verdict::Balances
    }
}
