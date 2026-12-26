//! Ranges with ends that are in, out or open. What a range means, such as a tax year, is for the caller.

mod bounds;
mod intervals;

pub use bounds::{lower_order, upper_order};
pub use intervals::Interval;
pub use std::ops::Bound;
