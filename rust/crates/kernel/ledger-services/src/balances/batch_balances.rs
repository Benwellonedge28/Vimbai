//! Many balances from one read of the journal, one per account asked, all at the same cut.

use std::collections::BTreeMap;

use crate::balances::balance_reader::read;
use crate::balances::balance_result::BalanceResult;
use crate::balances::request::BalanceRequest;
use crate::journal_read::journal_reader::Journal;

pub fn read_all(
    journal: &Journal,
    requests: &[(BalanceRequest, bool)],
) -> BTreeMap<String, BalanceResult> {
    requests
        .iter()
        .map(|(request, debit_normal)| {
            (
                request.account.clone(),
                read(journal, request, *debit_normal),
            )
        })
        .collect()
}
