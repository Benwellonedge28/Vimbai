//! Values that know their kind, and whether they are there at all.

mod comparison;
mod presence;
mod typed_value;

pub use comparison::{compare_values, same_value};
pub use presence::Presence;
pub use typed_value::{TypedValue, ValueKind};
