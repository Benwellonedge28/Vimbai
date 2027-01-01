//! How far a trial balance is out, in each currency, exactly and signed. A threshold may call it small; it never changes it.

use std::collections::BTreeMap;

use vimbai_common::Money;
use vimbai_ledger_core::balance_integrity::trial_balance_constraints::TrialBalance as Verdict;

pub fn out_by(verdict: &Verdict) -> BTreeMap<String, Money> {
    match verdict {
        Verdict::Off(by) => by.clone(),
        _ => BTreeMap::new(),
    }
}
