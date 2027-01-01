//! Reading the ledger on two axes: what had been recorded by a cut, and, of that, what was in effect in a window of business days.

pub mod as_effective_at;
pub mod as_known_at;
pub mod comparison;
pub mod effective_view;
pub mod query;
pub mod recorded_view;
pub mod subsequent_adjustments;
