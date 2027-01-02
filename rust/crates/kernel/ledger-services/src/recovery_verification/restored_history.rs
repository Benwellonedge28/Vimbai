//! The copy's entries in the same recorded order as the source's.

use crate::journal_read::journal_reader::Journal;
use crate::temporal::bitemporal::recorded_view::as_recorded;

pub fn same_order(source: &Journal, restored: &Journal) -> bool {
    let ids = |journal: &Journal| {
        as_recorded(journal)
            .iter()
            .map(|entry| entry.reference.id.clone())
            .collect::<Vec<_>>()
    };
    ids(source) == ids(restored)
}
