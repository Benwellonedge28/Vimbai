//! Each account's balance in each currency the same in both, not just the grand total.

use crate::journal_read::journal_reader::Journal;
use crate::projections::balance_projection::balances;
use crate::projections::discrepancy::differences;

pub fn differing(source: &Journal, restored: &Journal) -> Vec<(String, String)> {
    differences(&balances(source), &balances(restored))
}
