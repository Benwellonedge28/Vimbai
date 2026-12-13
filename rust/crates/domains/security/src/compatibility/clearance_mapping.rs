//! Historical clearance floors used exclusively by the compatibility simulation.

use crate::classification::registry::builtin_rank;

pub(crate) fn legacy_meets_floor(held: &str, required: &str) -> bool {
    builtin_rank(held).unwrap_or(0) >= builtin_rank(required).unwrap_or(0)
}
