//! How finely a number is written, and whether anything was lost in writing it.

mod context;
mod exactness;
mod representability;
mod scale;

pub use context::PrecisionContext;
pub use exactness::Exactness;
pub use representability::{coarsest_scale, is_representable, Coarsest};
pub use scale::Scale;
