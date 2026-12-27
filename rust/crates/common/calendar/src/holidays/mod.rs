//! Holidays: the rule each follows and the days it is kept.
//!
//! No country's holidays are written here. Whoever keeps the calendar says which it has.

mod holiday;
mod holiday_definition;
pub mod rules;
mod substitution;

pub use holiday::Holiday;
pub use holiday_definition::{HolidayDefinition, Rule};
pub use substitution::Moved;
