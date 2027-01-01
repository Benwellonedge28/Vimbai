//! Lines of the entries named, by id. Only posted entries are queried at all.

use crate::queries::result::Row;

pub fn keeps(entries: &[String], row: &Row) -> bool {
    entries.contains(&row.entry)
}
