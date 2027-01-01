//! An index is used only when it covers the cut asked; a stale index sends the read back to the journal.

pub fn usable(index_through: u64, cut: u64) -> bool {
    index_through >= cut
}
