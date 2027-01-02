//! Figures rebuilt in the copy are checked against the copy's journal before they are trusted.

use std::collections::BTreeMap;

use vimbai_common::Money;

use crate::journal_read::journal_reader::Journal;
use crate::projections::verification::agrees;

pub fn rebuilt_agree(kept: &BTreeMap<(String, String), Money>, restored: &Journal) -> bool {
    agrees(kept, restored).is_empty()
}
