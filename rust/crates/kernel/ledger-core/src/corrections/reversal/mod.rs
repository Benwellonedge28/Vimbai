//! A reversal is the exact mirror of one whole entry, in the same Book, and an entry has at most one.

pub mod account_binding;
pub mod currency_binding;
pub mod dimension_binding;
pub mod exact_match;
pub mod full_reversal;
pub mod line_multiplicity;
pub mod partial_reversal;
pub mod verification;

pub use full_reversal::check_full_reversal;
