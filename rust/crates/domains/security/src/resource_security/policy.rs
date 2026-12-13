//! Trusted deployment settings for one request admission boundary.

use std::{num::NonZeroUsize, time::Duration};

#[derive(Clone, Copy)]
pub struct AdmissionPolicy {
    capacity: NonZeroUsize,
    active: NonZeroUsize,
    deadline: Duration,
}

impl AdmissionPolicy {
    /// Reject contradictory or unrepresentable limits before creating the gate.
    pub fn new(active: NonZeroUsize, waiting: usize, deadline: Duration) -> Option<Self> {
        let capacity = NonZeroUsize::new(active.get().checked_add(waiting)?)?;
        if deadline.is_zero() {
            return None;
        }
        Some(Self {
            capacity,
            active,
            deadline,
        })
    }

    pub fn capacity(self) -> NonZeroUsize {
        self.capacity
    }

    pub fn active(self) -> NonZeroUsize {
        self.active
    }

    pub fn deadline(self) -> Duration {
        self.deadline
    }
}
