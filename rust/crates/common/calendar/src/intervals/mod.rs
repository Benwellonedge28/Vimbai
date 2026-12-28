//! Days that several periods have in common, and days that are left over.
//!
//! A period is a `DatePeriod` of `vimbai_common::temporal`: whole days, with the first and the last in it.

mod difference;
mod intersection;

pub use difference::left_of;
pub use intersection::shared;
