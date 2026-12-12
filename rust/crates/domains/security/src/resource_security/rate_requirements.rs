//! Optional monotonic start-rate budget with bounded retained credit.

use std::{
    num::NonZeroUsize,
    sync::Mutex,
    time::{Duration, Instant},
};

const TOKEN: u128 = Duration::from_secs(1).as_nanos();

struct Credit {
    sampled: Instant,
    available: u128,
}

pub struct StartRate {
    per_second: NonZeroUsize,
    capacity: u128,
    credit: Mutex<Credit>,
}

impl StartRate {
    pub fn new(per_second: NonZeroUsize, burst: NonZeroUsize, now: Instant) -> Self {
        let capacity = (burst.get() as u128).saturating_mul(TOKEN);
        Self {
            per_second,
            capacity,
            credit: Mutex::new(Credit {
                sampled: now,
                available: capacity,
            }),
        }
    }

    /// Consume one start. A clock regression or a failed budget lock refuses admission.
    pub fn try_start(&self, now: Instant) -> bool {
        let Ok(mut credit) = self.credit.lock() else {
            return false;
        };
        let Some(elapsed) = now.checked_duration_since(credit.sampled) else {
            return false;
        };
        let refill = elapsed
            .as_nanos()
            .saturating_mul(self.per_second.get() as u128);
        credit.available = credit.available.saturating_add(refill).min(self.capacity);
        credit.sampled = now;
        if let Some(remaining) = credit.available.checked_sub(TOKEN) {
            credit.available = remaining;
            true
        } else {
            false
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fractional_refills_are_retained_and_credit_is_capped() {
        let start = Instant::now();
        let rate = StartRate::new(NonZeroUsize::new(2).unwrap(), NonZeroUsize::MIN, start);
        assert!(rate.try_start(start));
        assert!(!rate.try_start(start + Duration::from_millis(250)));
        assert!(rate.try_start(start + Duration::from_millis(500)));
        assert!(!rate.try_start(start));
        let later = start + Duration::from_secs(5);
        assert!(rate.try_start(later));
        assert!(!rate.try_start(later));
    }
}
