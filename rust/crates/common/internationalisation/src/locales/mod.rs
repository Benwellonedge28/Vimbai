//! Languages: their tags, how each writes numbers, which falls back to which, and the register that holds them.

mod definition;
mod identifier;
pub mod inheritance;
#[path = "registry.rs"]
mod register;

pub use definition::{CodePlacement, LocaleDefinition, NumberSymbols};
pub use identifier::LocaleId;
pub use register::{LocaleRegistry, BUNDLED_EDITION};
