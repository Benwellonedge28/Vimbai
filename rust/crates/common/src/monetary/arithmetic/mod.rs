//! Arithmetic on amounts in one currency. Two currencies are never mixed and nothing is rounded unless a rounding is named.

mod addition;
mod comparison;
mod division;
mod multiplication;
mod subtraction;

pub use addition::{add, sum};
pub use comparison::compare;
pub use division::{divide_exactly, divide_rounded};
pub use multiplication::multiply;
pub use subtraction::subtract;
