//! A stream resumes after the last row taken.

use crate::queries::result::Row;
use crate::queries::streaming::checkpoint::Taken;

pub fn after<'a>(rows: &'a [Row], taken: Option<&Taken>) -> &'a [Row] {
    let start = taken.map_or(0, |mark| {
        rows.iter()
            .position(|row| row.key() > mark.through)
            .unwrap_or(rows.len())
    });
    &rows[start..]
}
