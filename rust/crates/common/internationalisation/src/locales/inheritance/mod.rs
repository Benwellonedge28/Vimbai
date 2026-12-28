//! Which language falls back to which.

mod cycle_detection;
mod fallback;

pub(crate) use cycle_detection::find_cycle;
pub(crate) use fallback::chain;
