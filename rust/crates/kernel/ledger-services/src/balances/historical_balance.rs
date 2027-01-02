//! A balance as it could be read on an earlier day: the journal as recorded by then, and only then the window.

use crate::balances::balance_reader::read;
use crate::balances::balance_result::BalanceResult;
use crate::balances::request::BalanceRequest;
use crate::journal_read::journal_reader::Journal;
use crate::ledger_read::historical_reader::as_recorded_by;

pub fn as_of(
    journal: &Journal,
    request: &BalanceRequest,
    debit_normal: bool,
    recorded_by: &str,
) -> BalanceResult {
    read(&as_recorded_by(journal, recorded_by), request, debit_normal)
}
