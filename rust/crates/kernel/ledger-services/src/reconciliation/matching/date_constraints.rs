//! Dates compared as the rows give them, never against today. A range runs from its first day up to, not including, its last.

use crate::reconciliation::matching::candidate::Row;

pub fn same_day(one: &Row, two: &Row) -> bool {
    one.day == two.day
}

pub fn in_range(row: &Row, from: &str, until: &str) -> bool {
    from <= row.day.as_str() && row.day.as_str() < until
}
