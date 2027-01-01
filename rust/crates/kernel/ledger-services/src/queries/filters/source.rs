//! Lines posted by the modules named.

use crate::queries::result::Row;

pub fn keeps(sources: &[String], row: &Row) -> bool {
    sources.contains(&row.source)
}
