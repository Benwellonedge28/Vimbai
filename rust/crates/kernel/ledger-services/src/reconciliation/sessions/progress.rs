//! Progress counted by rows placed at checkpoints, each row once, however often it was read.

use crate::reconciliation::sessions::checkpoint::Checkpoint;

pub fn placed(checkpoint: &Checkpoint, of: usize) -> (usize, usize) {
    (checkpoint.placed.len(), of)
}
