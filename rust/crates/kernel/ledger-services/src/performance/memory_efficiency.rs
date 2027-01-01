//! Rows handled a batch at a time, so a large Book does not have to be held at once. The rows and their order are unchanged.

pub use crate::queries::streaming::batch::batches;
