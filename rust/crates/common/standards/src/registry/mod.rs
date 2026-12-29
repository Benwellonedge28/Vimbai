//! The register of standards, checked as a whole, and the one that comes with the program.

mod lookup;
#[path = "registry.rs"]
mod register;

pub use lookup::find_by_title;
pub use register::{StandardsRegistry, BUNDLED_EDITION};

#[cfg(test)]
mod tests;
