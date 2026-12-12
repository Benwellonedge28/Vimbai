//! Versioned Book classifications and clearance comparison.
#![forbid(unsafe_code)]

pub mod assignments;
pub mod clearance;
pub mod compartments;
pub mod dominance;
pub mod evidence;
pub mod hierarchy;
pub mod migration;
pub mod model;
pub mod registry;
mod validation;

pub use registry::CLEARANCE_LEVELS;
