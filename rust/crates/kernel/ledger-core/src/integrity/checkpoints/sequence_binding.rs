//! Whether the history reaches the checkpoint's position. A history that ends before it has lost entries.

use crate::integrity::checkpoints::model::Checkpoint;

/// `Ok` when the history holds the checkpoint's position, or how many entries it holds when it does not.
pub fn reaches(checkpoint: &Checkpoint, history_length: u64) -> Result<(), u64> {
    if history_length >= checkpoint.sequence {
        Ok(())
    } else {
        Err(history_length)
    }
}
