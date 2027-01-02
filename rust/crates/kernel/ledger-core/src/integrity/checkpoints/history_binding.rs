//! Whether the history holds the checkpoint's commitment at the checkpoint's position. A different commitment there means the history
//! or the checkpoint was replaced.

use crate::integrity::checkpoints::model::Checkpoint;
use crate::integrity::digest::Digest;

/// `true` when the entry at the checkpoint's position has the checkpoint's commitment. `history` is the commitments in order, the first
/// at position 1; the caller has checked the history reaches the position.
pub fn holds(checkpoint: &Checkpoint, history: &[Digest]) -> bool {
    usize::try_from(checkpoint.sequence - 1)
        .ok()
        .and_then(|at| history.get(at))
        .is_some_and(|found| *found == checkpoint.head)
}
