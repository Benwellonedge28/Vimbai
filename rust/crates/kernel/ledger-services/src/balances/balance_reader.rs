//! A balance read from the posted journal for one account, currency and window, as the request asks for it.

use vimbai_common::Money;

use crate::balances::balance_basis::{Basis, Measure};
use crate::balances::balance_result::BalanceResult;
use crate::balances::net_movement::net;
use crate::balances::opening_balance::opening;
use crate::balances::request::BalanceRequest;
use crate::journal_read::journal_reader::Journal;
use crate::ledger_read::movements::inside;
use crate::ledger_read::reader::lines;

pub fn read(journal: &Journal, request: &BalanceRequest, debit_normal: bool) -> BalanceResult {
    let all = lines(journal, Some(&request.account));
    let basis = Basis {
        measure: request.measure,
        debit_normal,
        currency: request.currency.clone(),
    };
    let opened = opening(&all, &request.window, &request.currency, debit_normal);
    let moved = net(
        &inside(&all, &request.window),
        &request.currency,
        debit_normal,
    );
    let amount = match request.measure {
        Measure::Opening => opened,
        Measure::Movement => moved,
        Measure::Closing => crate::balances::closing_balance::closing(&opened, &[moved]),
    };
    BalanceResult::Verified { amount, basis }
}

/// A balance over a read that stopped early is what was read so far, and says so.
pub fn cut_short(so_far: Money, request: &BalanceRequest, debit_normal: bool) -> BalanceResult {
    BalanceResult::Incomplete {
        read_so_far: so_far,
        basis: Basis {
            measure: request.measure,
            debit_normal,
            currency: request.currency.clone(),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::journal_read::journal_reader::from_rows;
    use crate::ledger_read::Window;
    use serde_json::json;

    #[test]
    fn opening_movement_and_closing_of_one_window_add_up() {
        let entry = |id: &str, day: &str, amount: &str| {
            json!({"id": id, "status": "posted", "entry_date": day, "created_at": day,
                   "lines": [{"account_number": "1000", "debit": amount, "credit": "0"}, {"account_number": "3000", "debit": "0", "credit": amount}]})
        };
        let journal = from_rows(
            "b",
            &[
                entry("a", "2026-01-01", "50"),
                entry("b", "2026-02-02", "25"),
            ],
        )
        .unwrap();
        let ask = |measure| BalanceRequest {
            account: "1000".into(),
            measure,
            window: Window::days("2026-02-01", "2026-02-28"),
            currency: String::new(),
        };
        let amount = |measure| {
            read(&journal, &ask(measure), true)
                .amount()
                .cloned()
                .unwrap()
        };
        assert_eq!(amount(Measure::Opening), Money::parse("50").unwrap());
        assert_eq!(amount(Measure::Movement), Money::parse("25").unwrap());
        assert_eq!(amount(Measure::Closing), Money::parse("75").unwrap());
    }
}
