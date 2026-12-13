//! Bound the total number of requests ahead of and inside an ordered executor.

use std::sync::{
    atomic::{AtomicUsize, Ordering},
    Arc,
};

use super::policy::AdmissionPolicy;

pub struct AdmissionGate {
    capacity: usize,
    outstanding: AtomicUsize,
}

/// Capacity for one request from queue entry through completion or cancellation.
pub struct Reservation(Arc<AdmissionGate>);

impl AdmissionGate {
    pub fn new(policy: AdmissionPolicy) -> Arc<Self> {
        Arc::new(Self {
            capacity: policy.capacity().get(),
            outstanding: AtomicUsize::new(0),
        })
    }

    pub fn reserve(self: &Arc<Self>) -> Option<Reservation> {
        self.outstanding
            .try_update(Ordering::Relaxed, Ordering::Relaxed, |current| {
                (current < self.capacity).then(|| current + 1)
            })
            .ok()?;
        Some(Reservation(self.clone()))
    }
}

impl Drop for Reservation {
    fn drop(&mut self) {
        self.0.outstanding.fetch_sub(1, Ordering::Relaxed);
    }
}
