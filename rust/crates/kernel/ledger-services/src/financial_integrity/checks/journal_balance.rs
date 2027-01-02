//! Each posted entry's debits equal its credits in each currency, by the ledger kernel's rule.

use std::collections::BTreeMap;

use vimbai_common::Money;

use crate::financial_integrity::check_status::Status;
use crate::financial_integrity::evidence::Evidence;

pub fn check(evidence: &Evidence) -> Status {
    let mut problems = Vec::new();
    for entry in &evidence.journal.posted {
        let mut by_currency: BTreeMap<&str, Vec<(Money, Money)>> = BTreeMap::new();
        for line in &entry.lines {
            by_currency
                .entry(line.currency.as_str())
                .or_default()
                .push((line.debit.clone(), line.credit.clone()));
        }
        for (currency, lines) in by_currency {
            let report = vimbai_ledger_core::validate_money_lines(&lines);
            if report.total_debits != report.total_credits {
                problems.push(format!(
                    "entry {} does not balance in {}: debits {} and credits {}",
                    entry.reference.id,
                    if currency.is_empty() {
                        "the Book's money"
                    } else {
                        currency
                    },
                    report.total_debits.to_every_place(),
                    report.total_credits.to_every_place()
                ));
            }
        }
    }
    Status::of_problems(problems)
}
