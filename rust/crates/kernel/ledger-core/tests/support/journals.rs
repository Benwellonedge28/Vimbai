//! Two journals for the integration tests: ten dollars debited and credited, and the same with the credit short by one.

use vimbai_ledger_core::model::entry::Entry;

use super::fixtures::{line, sale};

pub fn balanced_ten(book: &str) -> Entry {
    sale(book, "j-balanced", "op-balanced", "10")
}

pub fn short_by_one(book: &str) -> Entry {
    let mut entry = sale(book, "j-short", "op-short", "10");
    entry.lines[1] = line("2", "sales", "0", "9");
    entry
}
