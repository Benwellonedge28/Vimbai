//! Totals over entries read, one per currency, with the coverage they were read with. A total over a cut-short read is a total of what
//! was read, and says so.

use std::collections::BTreeMap;

use vimbai_common::Money;

use crate::foundation::completeness::Completeness;
use crate::journal_read::journal_reader::JournalRecord;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Summary {
    pub entries: usize,
    /// Debits and credits by currency; the Book's own currency is written as an empty string.
    pub by_currency: BTreeMap<String, (Money, Money)>,
    pub coverage: Completeness,
}

pub fn summarise(entries: &[JournalRecord], coverage: Completeness) -> Summary {
    let mut by_currency: BTreeMap<String, (Money, Money)> = BTreeMap::new();
    for line in entries.iter().flat_map(|entry| entry.lines.iter()) {
        let (debit, credit) = by_currency
            .remove(&line.currency)
            .unwrap_or_else(|| (Money::zero(), Money::zero()));
        by_currency.insert(
            line.currency.clone(),
            (debit.plus(&line.debit), credit.plus(&line.credit)),
        );
    }
    Summary {
        entries: entries.len(),
        by_currency,
        coverage,
    }
}

impl Summary {
    /// The totals as whole-journal totals, only when the read covered the whole journal.
    pub fn full_totals(&self) -> Option<&BTreeMap<String, (Money, Money)>> {
        (self.coverage == Completeness::Complete).then_some(&self.by_currency)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_cut_short_read_gives_no_full_totals() {
        assert!(summarise(&[], Completeness::Partial)
            .full_totals()
            .is_none());
        assert!(summarise(&[], Completeness::Complete)
            .full_totals()
            .is_some());
    }
}
