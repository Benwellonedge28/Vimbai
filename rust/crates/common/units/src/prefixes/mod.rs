//! Kilo, milli, mebi and the rest.

mod binary_prefix;
mod decimal_prefix;
mod prefix;

pub(crate) use prefix::split;
pub use prefix::{Prefix, PrefixPolicy};
