//! A move is written only if the document is still at the revision the caller saw, so two moves never both land on one revision.

pub fn may_write(stored: u64, seen: u64) -> bool {
    stored == seen
}
