//! Checks made before a value is accepted.

mod numeric;
mod presence;
mod range;
mod resource_budget;
mod text;

pub use numeric::{admit_number, NumberRule};
pub use presence::{admit_optional, admit_required};
pub use range::admit_in_range;
pub use resource_budget::{Cancellation, WorkBudget, WorkCost};
pub use text::{admit_text, TextRule};
