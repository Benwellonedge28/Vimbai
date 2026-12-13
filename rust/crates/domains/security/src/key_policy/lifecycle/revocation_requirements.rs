//! Revocation also cuts off verification of pinned snapshots.

pub(crate) fn permits_use(revoked_at: Option<u64>, now: u64) -> bool {
    revoked_at.is_none_or(|revoked_at| now < revoked_at)
}

pub(crate) fn cap_deadline(deadline: u64, revoked_at: Option<u64>) -> u64 {
    revoked_at.map_or(deadline, |revoked_at| deadline.min(revoked_at))
}
