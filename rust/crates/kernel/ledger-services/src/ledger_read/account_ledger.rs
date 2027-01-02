//! One account's ledger over a window: opening, each movement with its running position, and closing. It speaks for the account and
//! nothing else; no Book total is read from it.

use vimbai_common::Money;

use crate::journal_read::journal_reader::Journal;
use crate::ledger_read::closing_position::closing;
use crate::ledger_read::completeness::LedgerCoverage;
use crate::ledger_read::ledger_entry::LedgerLine;
use crate::ledger_read::ledger_window::Window;
use crate::ledger_read::movements::inside;
use crate::ledger_read::opening_position::opening;
use crate::ledger_read::reader::lines;
use crate::ledger_read::running_position::running;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AccountLedger {
    pub account: String,
    pub window: Window,
    pub opening: Money,
    pub lines: Vec<(LedgerLine, Option<Money>)>,
    pub closing: Option<Money>,
    pub coverage: LedgerCoverage,
}

pub fn ledger(
    journal: &Journal,
    account: &str,
    debit_normal: bool,
    window: &Window,
) -> AccountLedger {
    let all = lines(journal, Some(account));
    let start = opening(&all, window.from.as_deref(), debit_normal);
    let moved = inside(&all, window);
    let positions = running(&start, &moved, debit_normal, None);
    let closed = closing(&positions, &start);
    AccountLedger {
        account: account.to_owned(),
        window: window.clone(),
        opening: start,
        lines: moved.into_iter().cloned().zip(positions).collect(),
        closing: closed,
        coverage: LedgerCoverage::Complete,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::journal_read::journal_reader::from_rows;
    use serde_json::json;

    fn entry(id: &str, day: &str, debit: &str, credit: &str) -> serde_json::Value {
        json!({"id": id, "status": "posted", "entry_date": day, "created_at": day,
               "lines": [{"account_number": "1000", "debit": debit, "credit": credit, "line_no": 1},
                         {"account_number": "4000", "debit": credit, "credit": debit, "line_no": 2}]})
    }

    #[test]
    fn opening_movements_running_and_closing_agree() {
        let journal = from_rows(
            "b",
            &[
                entry("a", "2026-01-05", "100", "0"),
                entry("b", "2026-02-01", "30", "0"),
                entry("c", "2026-02-10", "0", "20"),
            ],
        )
        .unwrap();
        let bank = ledger(
            &journal,
            "1000",
            true,
            &Window::days("2026-02-01", "2026-02-28"),
        );
        assert_eq!(bank.opening, Money::parse("100").unwrap());
        assert_eq!(bank.lines.len(), 2);
        assert_eq!(bank.lines[0].1, Some(Money::parse("130").unwrap()));
        assert_eq!(bank.closing, Some(Money::parse("110").unwrap()));
    }

    #[test]
    fn a_gap_leaves_no_closing_position() {
        let one = LedgerLine {
            entry: "e".into(),
            line: 1,
            effective: "2026-01-01".into(),
            account: "1".into(),
            currency: String::new(),
            debit: Money::parse("5").unwrap(),
            credit: Money::zero(),
            description: String::new(),
        };
        let positions = running(&Money::zero(), &[&one, &one], true, Some(1));
        assert_eq!(positions[1], None);
        assert_eq!(closing(&positions, &Money::zero()), None);
    }
}
