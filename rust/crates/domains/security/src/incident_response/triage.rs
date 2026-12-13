//! Confirm the scoped incident after retaining the initial evidence.

use super::Checkpoint;

pub(super) const REQUIRED: &[Checkpoint] =
    &[Checkpoint::PreservedOriginal, Checkpoint::ConfirmedScope];
