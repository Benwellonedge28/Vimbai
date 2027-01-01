//! A reversal is the exact mirror of one whole entry, in the same Book, and an entry has at most one.

pub mod full_reversal;
pub mod partial_reversal;

pub use full_reversal::check_full_reversal;
