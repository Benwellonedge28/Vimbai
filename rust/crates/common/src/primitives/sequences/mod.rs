//! Places in a numbered sequence. Handing out the real next number belongs to whoever keeps the sequence.

mod exhaustion;
mod progression;
mod representation;

pub use exhaustion::next_ordinal;
pub use progression::{advance, check_follows};
pub use representation::{compare_places, SequencePlace};
