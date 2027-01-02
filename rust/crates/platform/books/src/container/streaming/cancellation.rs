//! Cancelling a stream between chunks. A cancelled write leaves nothing published; a cancelled read reports partial.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use crate::errors::BookError;

#[derive(Clone, Debug, Default)]
pub struct Cancel(Arc<AtomicBool>);

impl Cancel {
    pub fn cancel(&self) {
        self.0.store(true, Ordering::SeqCst);
    }

    /// Called between chunks: stops the stream once cancelled.
    pub fn check(&self) -> Result<(), BookError> {
        if self.0.load(Ordering::SeqCst) {
            Err(BookError::UnknownOutcome(
                "The transfer was cancelled; nothing was published.".into(),
            ))
        } else {
            Ok(())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_cancel_stops_at_the_next_check() {
        let cancel = Cancel::default();
        assert!(cancel.check().is_ok());
        cancel.clone().cancel();
        assert!(cancel.check().is_err());
    }
}
