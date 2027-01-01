//! An older route is retired only when nothing still calls it and its old records still read.

pub fn may_retire(callers: usize, old_records_read: bool) -> bool {
    callers == 0 && old_records_read
}
