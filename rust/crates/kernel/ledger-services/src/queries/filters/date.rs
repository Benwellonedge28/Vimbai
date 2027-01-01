//! Lines of entries dated from the first day up to, not including, the last.

use crate::queries::result::Row;

pub fn keeps(from: &str, until: &str, row: &Row) -> bool {
    from <= row.day.as_str() && row.day.as_str() < until
}
