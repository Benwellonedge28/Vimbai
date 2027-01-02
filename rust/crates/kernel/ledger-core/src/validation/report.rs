//! A validation report: the exact totals, every finding, and whether the whole entry was checked. Totals over only the lines that passed
//! their own checks are never reported as the entry balancing.

use vimbai_common::Money;

use crate::invariants::evaluation::evaluate;
use crate::model::entry::Entry;

#[derive(Debug, PartialEq, Eq)]
pub struct Report {
    pub debits: Money,
    pub credits: Money,
    pub findings: Vec<&'static str>,
    pub balances: bool,
}

pub fn report(entry: &Entry) -> Report {
    let findings: Vec<&'static str> = evaluate(entry).iter().map(|one| one.error.code()).collect();
    let debits = Money::sum(entry.lines.iter().map(|one| &one.debit));
    let credits = Money::sum(entry.lines.iter().map(|one| &one.credit));
    Report {
        balances: findings.is_empty() && debits == credits,
        debits,
        credits,
        findings,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::{entry, line};

    #[test]
    fn equal_totals_with_a_bad_line_do_not_balance() {
        let both = entry(
            "b",
            "e",
            vec![line("1", "cash", "5", "5"), line("2", "sales", "0", "0")],
        );
        let out = report(&both);
        assert_eq!(out.debits, out.credits);
        assert!(!out.balances);
        assert!(!out.findings.is_empty());
    }
}
