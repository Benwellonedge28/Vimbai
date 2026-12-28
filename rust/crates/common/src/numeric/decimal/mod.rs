//! Exact decimal numbers.

mod arithmetic;
mod canonical;
mod comparison;
mod parsing;
mod representation;

pub use arithmetic::{add_decimal, divide_decimal, multiply_decimal, subtract_decimal};
pub use canonical::{canonical_decimal, CANONICAL_EDITION, CANONICAL_NAME};
pub use comparison::compare_decimal;
pub use parsing::parse_decimal;
pub use representation::Decimal;
