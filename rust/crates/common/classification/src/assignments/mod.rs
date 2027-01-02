//! What a subject is classified as, by whom and for which days. The subject is a name the caller gives; this crate never reads it.

mod assignment;
mod effective_period;

pub use assignment::{AssignmentMethod, ClassificationAssignment, SubjectReference};
pub use effective_period::Period;
