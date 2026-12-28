//! Editions of schemes, each checked as a whole and never changed after, and the register that holds them.

mod lookup;
#[path = "registry.rs"]
mod register;
mod registry_builder;

pub use lookup::{CodeLookup, CodeQuery};
pub use register::{ClassificationReference, ClassificationRegistry, SchemeEdition};
pub use registry_builder::EditionBuilder;

#[cfg(test)]
pub(crate) mod tests;
