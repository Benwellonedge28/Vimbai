//! A trial balance built from the posted journal: each account's net figure in each currency over the window asked, totals by
//! currency, and the ledger kernel's verdict over the whole Book.

use std::collections::{BTreeMap, BTreeSet};

use vimbai_common::dates::{on_or_after, on_or_before};
use vimbai_common::Money;
use vimbai_ledger_core::balance_integrity::running_balance::{BalanceKey, Balances};
use vimbai_ledger_core::balance_integrity::trial_balance_constraints::trial_balance;
use vimbai_ledger_core::foundation::identifiers::AccountId;

use crate::journal_read::journal_reader::Journal;
use crate::trial_balance::account_rows::Row;
use crate::trial_balance::completeness::Cover;
use crate::trial_balance::request::{Kind, TrialBalanceRequest};
use crate::trial_balance::result::TrialBalanceResult;

pub fn build(
    journal: &Journal,
    request: &TrialBalanceRequest,
    chart: &BTreeSet<String>,
) -> TrialBalanceResult {
    let window = &request.window;
    let counts = |day: &str| match request.kind {
        Kind::Opening => window
            .from
            .as_deref()
            .is_some_and(|first| !on_or_after(day, first)),
        Kind::Movement => {
            window
                .from
                .as_deref()
                .is_none_or(|first| on_or_after(day, first))
                && window
                    .until
                    .as_deref()
                    .is_none_or(|last| on_or_before(day, last))
        }
        Kind::Closing => window
            .until
            .as_deref()
            .is_none_or(|last| on_or_before(day, last)),
    };
    let mut net: BTreeMap<(String, String), Money> = BTreeMap::new();
    for entry in journal
        .posted
        .iter()
        .filter(|entry| counts(&entry.effective))
    {
        for line in &entry.lines {
            let held = net
                .entry((line.account.clone(), line.currency.clone()))
                .or_insert_with(Money::zero);
            *held = held.plus(&line.debit).minus(&line.credit);
        }
    }
    let cover = if request.accounts.is_some() {
        Cover::Part
    } else {
        Cover::WholeBook
    };
    let mut balances = Balances::new();
    for ((account, currency), amount) in &net {
        if let Ok(id) = AccountId::new(account) {
            balances.insert(
                BalanceKey {
                    account: id,
                    currency: currency.clone(),
                },
                amount.clone(),
            );
        }
    }
    let verdict = trial_balance(&balances, cover == Cover::WholeBook);
    let mut rows = Vec::new();
    let mut totals: BTreeMap<String, (Money, Money)> = BTreeMap::new();
    for ((account, currency), amount) in &net {
        if request
            .accounts
            .as_ref()
            .is_some_and(|shown| !shown.contains(account))
        {
            continue;
        }
        let row = Row::of(account, currency, chart.contains(account), amount);
        let (debit, credit) = totals
            .remove(currency)
            .unwrap_or_else(|| (Money::zero(), Money::zero()));
        totals.insert(
            currency.clone(),
            (debit.plus(&row.debit), credit.plus(&row.credit)),
        );
        rows.push(row);
    }
    TrialBalanceResult {
        rows,
        totals,
        cover,
        verdict,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::journal_read::journal_reader::from_rows;
    use crate::ledger_read::Window;
    use serde_json::json;

    fn journal() -> Journal {
        let entry = |id: &str, day: &str, currency: &str| {
            json!({"id": id, "status": "posted", "entry_date": day, "created_at": day,
                   "lines": [{"account_number": "1000", "debit": "10", "credit": "0", "currency": currency},
                             {"account_number": "4000", "debit": "0", "credit": "10", "currency": currency}]})
        };
        from_rows(
            "b",
            &[
                entry("a", "2026-01-01", "USD"),
                entry("b", "2026-02-01", "ZAR"),
            ],
        )
        .unwrap()
    }

    #[test]
    fn a_whole_book_balances_in_each_currency_and_a_part_is_not_judged() {
        let chart: BTreeSet<String> = ["1000".to_owned()].into();
        let whole = build(
            &journal(),
            &TrialBalanceRequest {
                kind: Kind::Closing,
                window: Window::default(),
                accounts: None,
            },
            &chart,
        );
        assert!(whole.balances());
        assert_eq!(whole.totals.len(), 2, "one total per currency");
        assert!(
            !whole
                .rows
                .iter()
                .find(|row| row.account == "4000")
                .unwrap()
                .in_chart
        );
        let part = build(
            &journal(),
            &TrialBalanceRequest {
                kind: Kind::Closing,
                window: Window::default(),
                accounts: Some(vec!["1000".into()]),
            },
            &chart,
        );
        assert!(!part.balances());
        assert_eq!(part.cover, Cover::Part);
    }

    #[test]
    fn opening_movement_and_closing_split_at_the_window() {
        let chart = BTreeSet::new();
        let window = Window::days("2026-02-01", "2026-02-28");
        let rows = |kind| {
            build(
                &journal(),
                &TrialBalanceRequest {
                    kind,
                    window: window.clone(),
                    accounts: None,
                },
                &chart,
            )
            .totals
        };
        assert!(
            rows(Kind::Opening).contains_key("USD") && !rows(Kind::Opening).contains_key("ZAR")
        );
        assert!(
            rows(Kind::Movement).contains_key("ZAR") && !rows(Kind::Movement).contains_key("USD")
        );
        assert_eq!(rows(Kind::Closing).len(), 2);
    }
}
