//! Names for things. Holding an identifier proves neither that the thing exists nor that the holder may see it.

mod generation;
mod namespace;
mod parsing;
mod representation;
mod validation;

pub use generation::{derived_key, random_hex, random_key, RandomSource, SystemRandom};
pub use namespace::Namespace;
pub use parsing::{read_key, Spelling};
pub use representation::Identifier;
pub use validation::{expect_namespace, validate_key, LONGEST_KEY};
