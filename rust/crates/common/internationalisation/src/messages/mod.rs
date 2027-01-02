//! Messages in each language, with typed values put in their places.

mod pattern;
mod registry;
mod resolution;

pub use pattern::{placeholders, Argument};
pub use registry::MessageCatalogue;
pub use resolution::{render, Rendered};
