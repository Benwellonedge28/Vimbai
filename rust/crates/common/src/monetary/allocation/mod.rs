//! Sharing an amount out so that the shares add back to it, to the last cent.

mod proportional;
mod reconciliation;
mod remainder;
mod weighted;

pub use reconciliation::{allocate, Allocation, Share};
pub use weighted::Weights;
