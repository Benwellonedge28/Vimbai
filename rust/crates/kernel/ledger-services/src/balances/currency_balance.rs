//! An account's balance in each currency it moved in, one figure each. Turning them into one currency needs a rate someone gave and a
//! request that asked for it; this never does it by itself.

use std::collections::{BTreeMap, BTreeSet};

use vimbai_common::Money;

use crate::balances::net_movement::net;
use crate::ledger_read::ledger_entry::LedgerLine;

pub fn by_currency(lines: &[&LedgerLine], debit_normal: bool) -> BTreeMap<String, Money> {
    let currencies: BTreeSet<&str> = lines.iter().map(|line| line.currency.as_str()).collect();
    currencies
        .into_iter()
        .map(|currency| (currency.to_owned(), net(lines, currency, debit_normal)))
        .collect()
}
