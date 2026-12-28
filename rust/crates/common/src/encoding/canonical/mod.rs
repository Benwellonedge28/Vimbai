//! One written form for each value, so that equal values give equal bytes. Bytes that were stored or hashed in an older form keep it.

mod decimal;
mod integer;
mod ordering;
mod text;

pub use decimal::{read_canonical_decimal, read_stated, write_stated, StatedDecimal};
pub use integer::{read_integer, write_integer};
pub use ordering::{in_key_order, write_record};
pub use text::{comparison_text, frame};
