//! Adding many values up exactly, and keeping track of which ones were added. Nothing here knows what an invoice or a payment is.

mod incremental;
mod keyed;
mod merge;
mod ordered;
mod signed_movement;
mod sum;

pub use incremental::RunningTotal;
pub use keyed::KeyedTotals;
pub use merge::merge_totals;
pub use ordered::{first_seen, fully_ordered};
pub use signed_movement::{closing, reconcile, Movement};
pub use sum::{sum_measures, Measure};
