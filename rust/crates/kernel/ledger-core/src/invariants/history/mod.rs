//! What history must keep: an entry read is the entry committed, each entry counts once, and a view as known on a day stays as it was.

pub mod historical_consistency;
pub mod immutability;
pub mod uniqueness;
