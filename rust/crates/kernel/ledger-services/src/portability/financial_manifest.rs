//! What a package holds, by stable id: accounts and entries.

use std::collections::BTreeSet;

use crate::journal_read::journal_reader::Journal;
use crate::portability::{account_manifest, journal_manifest};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FinancialManifest {
    pub book: String,
    pub cut: u64,
    pub accounts: Vec<(String, u64)>,
    pub entries: Vec<(String, usize)>,
}

impl FinancialManifest {
    pub fn of(
        book: &str,
        cut: u64,
        journal: &Journal,
        chart: &BTreeSet<String>,
        chart_edition: u64,
    ) -> Self {
        Self {
            book: book.to_owned(),
            cut,
            accounts: account_manifest::of(chart, chart_edition),
            entries: journal_manifest::of(journal),
        }
    }
}
