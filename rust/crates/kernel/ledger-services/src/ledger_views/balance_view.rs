//! Balances by account, each currency shown apart, never added through a guessed rate.

use std::collections::BTreeMap;

use vimbai_common::Money;

use crate::journal_read::journal_reader::Journal;
use crate::queries::aggregation::account_totals::by_account;
use crate::queries::{run, QueryRequest};

pub fn balances(journal: &Journal, cut: u64) -> BTreeMap<(String, String), Money> {
    by_account(&run(journal, &QueryRequest::new(vec![]), cut).rows)
}
