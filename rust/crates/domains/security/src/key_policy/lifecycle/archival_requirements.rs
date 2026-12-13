//! Determine whether a retired key remains eligible for an independently pinned read.

use super::generation_requirements::KeyLifetime;

pub(crate) fn may_verify(lifetime: KeyLifetime, effective_at: u64, now: u64) -> bool {
    now >= lifetime.not_before
        && now < lifetime.verify_until
        && (lifetime.not_before..lifetime.publish_until).contains(&effective_at)
}
