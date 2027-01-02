//! A short history for the integration tests: an original sale of ten dollars in January and a correction of two in February, kept as
//! two separate entries.

use vimbai_common::temporal::read_date;
use vimbai_ledger_core::model::entry::Entry;

use super::fixtures::{line, sale};

pub fn original_and_correction(book: &str) -> (Entry, Entry) {
    let original = sale(book, "h-original", "op-original", "10");
    let mut correction = sale(book, "h-correction", "op-correction", "2");
    correction.effective = Some(read_date("2027-02-03").expect("a day"));
    correction.lines = vec![line("1", "sales", "2", "0"), line("2", "cash", "0", "2")];
    (original, correction)
}
