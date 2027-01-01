//! A snapshot reused only for the same Book, selection and level, while its lease lasts.

pub fn reusable(same_request: bool, lease_until: u64, now: u64) -> bool {
    same_request && now <= lease_until
}
