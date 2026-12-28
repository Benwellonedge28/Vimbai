//! Walking up and down a scheme, without recursion and within the caller's budget.

mod cycle_detection;
mod walk;

pub(crate) use cycle_detection::find_cycle;
pub use walk::{ancestors, descendants};
